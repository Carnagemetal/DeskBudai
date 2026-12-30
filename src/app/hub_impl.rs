//! What the hub does: what is sent to the bots and the Companions, and what is saved.

use super::*;

impl Hub {
    /// An app came to the front (program file name, window title).
    pub fn saw_app(&self, exe: &str, title: &str) {
        let mut r = self.recent.lock().unwrap();
        if r.first().is_some_and(|(e, _)| e == exe) {
            r[0].1 = title.to_string();
            return;
        }
        r.retain(|(e, _)| e != exe);
        r.insert(0, (exe.to_string(), title.to_string()));
        r.truncate(10);
    }
    pub fn recent_apps(&self) -> Value {
        json!(self.recent.lock().unwrap().iter().map(|(e, t)| json!({"exe": e, "title": t.chars().take(80).collect::<String>()})).collect::<Vec<_>>())
    }

    pub fn cfg(&self) -> Arc<Config> {
        self.cfg.read().unwrap().clone()
    }

    pub fn config_path(&self) -> PathBuf {
        self.path.clone()
    }

    /// An API key saved in the app ("anthropic", "openai" or "xai").
    pub fn key(&self, id: &str) -> Option<String> {
        let mut k = self.keys.lock().unwrap();
        self.read_keys(&mut k).ok()?.get(id).and_then(|v| v.as_str()).filter(|k| !k.is_empty()).map(String::from)
    }

    /// The keys, read from their file the first time. An error while it can't be read: then nothing may be saved over it.
    pub(crate) fn read_keys<'a>(&self, k: &'a mut Option<Map>) -> Result<&'a mut Map> {
        if k.is_none() {
            *k = Some(crate::seal::load(&self.keys_path).context("the saved keys")?);
        }
        k.as_mut().context("the saved keys")
    }

    pub(crate) fn set_key(&self, id: &str, key: &str) -> Result<()> {
        let mut k = self.keys.lock().unwrap();
        let k = self.read_keys(&mut k)?;
        if key.is_empty() {
            k.remove(id);
        } else {
            k.insert(id.into(), json!(key));
        }
        crate::seal::write(&self.keys_path, k).context("saving the keys file")
    }

    /// Encrypt the secrets files an older version left plain. Under the keys' lock, so a save can't cross it.
    pub fn seal_old_secrets(&self) {
        let _keys = self.keys.lock().unwrap();
        for f in [self.keys_path.clone(), self.config_path().with_file_name("deskbot_net.json"), self.config_path().with_file_name("deskbot_bots.json")] {
            if let Err(e) = crate::seal::seal_old(&f) {
                tracing::warn!("couldn't encrypt {}: {e}", f.file_name().unwrap_or_default().to_string_lossy());
            }
        }
    }

    /// Seal the link token in the settings file, and in the copy of the save before, if an older version left it plain.
    pub fn seal_token(&self) {
        let _saving = self.saving();
        let mut raw = self.raw.lock().unwrap().clone();
        let cfg = self.cfg();
        if cfg!(windows) && !cfg.token.is_empty() && !token_sealed(&raw) {
            let r = crate::seal::word(&cfg.token).and_then(|t| Ok((t, cfg.token_previous.iter().map(|t| crate::seal::word(t)).collect::<Result<Vec<_>>>()?)));
            let r = r.and_then(|(t, prev)| {
                raw["token"] = json!(t);
                raw["token_previous"] = json!(prev);
                self.write_raw(raw)
            });
            match r {
                Ok(()) => info!("the link token in the settings file is encrypted now"),
                Err(e) => return warn!("couldn't encrypt the link token: {e:#}"),
            }
        }
        // the copy still has what the file had before that
        let bak = self.path.with_extension("json.bak");
        let old: Option<Value> = std::fs::read(&bak).ok().and_then(|b| serde_json::from_slice(&b).ok());
        if cfg!(windows) && old.is_some_and(|v| !token_sealed(&v)) {
            let _ = std::fs::copy(&self.path, &bak);
        }
    }

    /// No copy of the link token in the settings file, or in the one from the save before, can be read as text.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn token_is_sealed(&self) -> bool {
        let bak = std::fs::read(self.path.with_extension("json.bak")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
        token_sealed(&self.raw.lock().unwrap()) && bak.is_none_or(|v| token_sealed(&v))
    }

    /// "sk-…abcd": enough to tell keys apart, never the key.
    pub(crate) fn key_hint(&self, id: &str) -> Value {
        match self.key(id) {
            Some(k) if k.chars().count() > 8 => json!(format!("{}…{}", k.chars().take(3).collect::<String>(), k.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect::<String>())),
            Some(_) => json!("saved"),
            None => Value::Null,
        }
    }

    /// Say something out loud on the bot (or the companion when the bot isn't there).
    pub fn say(&self, text: &str) -> bool {
        self.say_on(&[], text)
    }
    /// The same on these bots (none: the first one), as far as they're connected and may have private things.
    pub fn say_on(&self, on: &[String], text: &str) -> bool {
        self.say_via(on, text, "")
    }
    /// The same for what may still be heard in quiet hours (`via`: as in quiet.rs).
    pub fn say_via(&self, on: &[String], text: &str, via: &str) -> bool {
        let cfg = self.cfg();
        if cfg.voice.tts.is_empty() {
            return false;
        }
        let boards: Vec<_> = {
            let l = self.boards.lock().unwrap();
            let may = |b: &&Board| crate::bots::live(&b.id).is_some_and(|x| x.private);
            let way = |b: &Board| (b.id.clone(), b.tx.clone());
            if on.is_empty() { lead(&l).filter(may).map(way).into_iter().collect() } else { l.iter().filter(|b| on.contains(&b.id)).filter(may).map(way).collect() }
        };
        if boards.is_empty() {
            let Some((_, tx)) = self.desk_tx().filter(|(id, _)| crate::quiet::heard(id, via)) else { return false };
            tokio::spawn(crate::speak(crate::desk::cfg_for(cfg, 100, crate::bots::DESK), tx, text.to_string()));
            return true;
        }
        let boards: Vec<_> = boards.into_iter().filter(|(id, _)| crate::quiet::heard(id, via)).collect();
        if boards.is_empty() {
            return false;
        }
        // one after another when it's heard on the PC, where they'd be the same speaker
        let pc = cfg.voice.route("speech") != "bot";
        for (id, tx) in boards.into_iter().take(if pc { 1 } else { usize::MAX }) {
            tokio::spawn(crate::speak(crate::bots::cfg_for(&id, cfg.clone()), tx, text.to_string()));
        }
        true
    }

    /// Something for this one bot to say from its own speaker, wherever answers are heard. False: it can't, or isn't to.
    pub fn say_there(&self, id: &str, text: &str) -> bool {
        let cfg = self.cfg();
        if cfg.voice.tts.is_empty() || cfg.voice.speak == "off" || !crate::quiet::heard(id, "") {
            return false;
        }
        let Some(tx) = self.boards.lock().unwrap().iter().find(|b| b.id == id).map(|b| b.tx.clone()) else { return false };
        let mut c = (*cfg).clone();
        c.voice.output = "bot".into();
        tokio::spawn(crate::speak(Arc::new(c), tx, text.to_string()));
        true
    }

    /// The bot connected with the new token: stop accepting the old ones.
    pub fn forget_previous_tokens(&self) {
        let _saving = self.saving();
        let mut raw = self.raw.lock().unwrap().clone();
        raw["token_previous"] = json!([]);
        if let Err(e) = self.write_raw(raw) {
            warn!("couldn't drop the old token: {e:#}");
        } else {
            info!("the bot has the new token; the old one is no longer accepted");
        }
    }

    /// Hold this from copying the settings until they're written, so that two changes at once are both kept.
    pub(crate) fn saving(&self) -> std::sync::MutexGuard<'static, ()> {
        static SAVING: Mutex<()> = Mutex::new(());
        SAVING.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Check, save and apply a whole new config.
    pub(crate) fn write_raw(&self, raw: Value) -> Result<()> {
        let cfg = serde_json::from_value::<Config>(raw.clone()).context("the change would break the config")?.named();
        // (a token Windows can't open stays as it is, and doesn't stop other settings from being saved)
        if cfg.token.is_empty() && !crate::seal::word_is_locked(&raw["token"]) {
            bail!("the settings would have no link token");
        }
        let text = serde_json::to_string_pretty(&raw)?;
        if self.path.exists() {
            let _ = std::fs::copy(&self.path, self.path.with_extension("json.bak"));
        }
        crate::files::write(&self.path, &text).context("saving the config")?;
        *self.raw.lock().unwrap() = raw;
        *self.cfg.write().unwrap() = Arc::new(cfg);
        Ok(())
    }

    /// An install or a build is running.
    pub fn busy(&self) -> bool {
        self.job.lock().unwrap().is_some()
    }
    /// The settings as they're saved.
    pub fn raw(&self) -> Value {
        self.raw.lock().unwrap().clone()
    }
    /// The bot itself is connected, not only the Companion.
    pub fn bot_here(&self) -> bool {
        !self.boards.lock().unwrap().is_empty()
    }
    /// This bot is connected.
    pub fn here(&self, id: &str) -> bool {
        self.boards.lock().unwrap().iter().any(|b| b.id == id)
    }
    /// How this bot is doing, if it's connected.
    pub fn board(&self, id: &str) -> Option<Value> {
        self.boards.lock().unwrap().iter().find(|b| b.id == id).map(|b| {
            json!({"link": b.n, "peer": b.peer, "sealed": b.sealed, "for": b.since.elapsed().as_secs(), "settings": b.settings, "timing": b.timer.is_some_and(|t| t > std::time::Instant::now())})
        })
    }
    /// Every connected bot's link is encrypted.
    pub fn all_sealed(&self) -> bool {
        self.boards.lock().unwrap().iter().all(|b| b.sealed)
    }
    /// The first bot's settings as it last reported them (while it's away, the next one's).
    pub(crate) fn settings(&self) -> Value {
        lead(&self.boards.lock().unwrap()).map(|b| b.settings.clone()).unwrap_or_default()
    }

    pub fn event(&self, v: Value) {
        let _ = self.events.send(v.to_string());
    }

    /// Download progress for a voice (100 = done).
    pub fn voice_event(&self, key: &str, pct: u64) {
        self.event(json!({"k": "voice", "key": key, "pct": pct}));
    }

    pub(crate) fn log(&self, line: impl Into<String>) {
        let line = line.into();
        self.event(json!({"k": "log", "line": line}));
    }

    // ---------------------------------------------------------------- the bot ---

    /// Which bots are connected now: 1 the board, 2 the desktop one (both: 3).
    pub fn bots(&self) -> u8 {
        self.bot_here() as u8 | (self.desk_here() as u8) << 1
    }

    /// Which connections those are (0: none). Unlike `bots`, this changes when a bot restarts and is back before its old
    /// link is known to be gone.
    pub fn links(&self) -> [u64; 2] {
        [lead(&self.boards.lock().unwrap()).map_or(0, |b| b.n + 1), self.lead_desk().and_then(|id| self.desks.lock().unwrap().iter().find(|d| d.id == id).map(|d| d.n + 1)).unwrap_or(0)]
    }

    /// The desktop DeskBudai connected: it gets the face the board has, so they look alike.
    pub fn desk_connected(&self, n: u64, id: &str, tx: mpsc::UnboundedSender<Message>) {
        if let Some(look) = self.board_look() {
            let _ = tx.send(Message::text(look.to_string()));
        }
        if let Some(look) = crate::companions::look(id, &self.cfg()) {
            let _ = tx.send(Message::text(look.to_string()));
        }
        let _ = tx.send(Message::text(crate::companions::group_set(&self.cfg()).to_string()));
        {
            let mut l = self.desks.lock().unwrap();
            l.retain(|d| d.id != id);
            l.push(Desk { id: id.into(), n, tx });
        }
        self.tell_bot_mic();
        crate::companions::tell_again();
        crate::notes::to_desk(true);
        crate::desk::back();
        self.event(json!({"k": "state"}));
    }
    /// Tell the companion whether the board's microphone can be used, and is listening for the wake word.
    pub fn tell_bot_mic(&self) {
        let wake = self.settings()["wake_word"] == true;
        self.send_desk(json!({"t": "bot_mic", "here": self.lends_mic(), "wake": wake}));
    }
    /// The Companion can listen with the first bot's microphone. Never another room's: what's said there would count as
    /// said to the Companion, which may do anything. The same goes for a first bot that has been told what it mayn't do.
    pub fn lends_mic(&self) -> bool {
        self.here(crate::bots::MAIN) && crate::bots::live(crate::bots::MAIN).is_some_and(|b| b.pc && b.private)
    }
    /// The companion listens with the board's microphone.
    pub fn companion_uses_bot_mic(&self) -> bool {
        self.desk_here() && self.lead_state()["mic"] == "bot"
    }
    /// The companion is showing and listening for the wake word with the PC's own microphone.
    pub fn companion_hears_wake(&self) -> bool {
        let hears = |s: &Value| s["wake"] == true && s["mic"] != "bot";
        let l = self.desk_ids();
        let s = self.desk_state.lock().unwrap();
        l.iter().any(|id| s.get(id).is_some_and(hears))
    }
    /// To the bot that lends the Companion its microphone.
    pub(crate) fn send_mic(&self, v: Value) -> bool {
        self.send_plain(crate::bots::MAIN, v)
    }
    /// The first bot, or while it's away the next one there.
    pub fn lead_id(&self) -> Option<String> {
        lead(&self.boards.lock().unwrap()).map(|b| b.id.clone())
    }
    /// To this bot alone, if it may have it.
    /// The button pages, with what's for this one only.
    pub fn send_pages(&self, id: &str) {
        let mut m = crate::keyboard::pages_for(&crate::bots::cfg_for(id, self.cfg()), id);
        m["t"] = json!("pages");
        self.send_to(id, m);
    }
    /// The order, the pages and the idle screen, each bot its own.
    pub fn send_all_pages(&self) {
        let cfg = self.cfg();
        for id in crate::bots::ids() {
            self.send_to(&id, page_messages(&crate::bots::cfg_for(&id, cfg.clone()))[0].clone());
            self.send_pages(&id);
            self.send_to(&id, crate::bots::idle_message(&id, &cfg));
        }
    }
    pub fn send_to(&self, id: &str, v: Value) -> bool {
        self.boards.lock().unwrap().iter_mut().find(|b| b.id == id).is_some_and(|b| b.send(&v))
    }
    /// The way to a bot, or to the Companion that leads, for something that takes a while (speech).
    pub(crate) fn way_to(&self, id: &str) -> Option<mpsc::UnboundedSender<Message>> {
        if id == crate::bots::DESK {
            let lead = self.lead_desk()?;
            return self.desks.lock().unwrap().iter().find(|d| d.id == lead).map(|d| d.tx.clone());
        }
        self.boards.lock().unwrap().iter().find(|b| b.id == id).map(|b| b.tx.clone())
    }
    /// The same whatever it may have: for taking things off its screen.
    pub fn send_plain(&self, id: &str, v: Value) -> bool {
        self.boards.lock().unwrap().iter().find(|b| b.id == id).is_some_and(|b| b.tx.send(Message::text(v.to_string())).is_ok())
    }
    /// Binary data for this bot or this Companion alone.
    pub(crate) fn send_raw(&self, id: &str, m: Message) -> bool {
        if crate::companions::is(id) {
            return self.desks.lock().unwrap().iter().filter(|d| d.id == id).fold(false, |sent, d| d.tx.send(m.clone()).is_ok() | sent);
        }
        self.boards.lock().unwrap().iter().find(|b| b.id == id).is_some_and(|b| b.tx.send(m).is_ok())
    }
    /// To these bots (none named: every one, and the companion). When none of them is there it's for the companion.
    pub fn send_for(&self, on: &[String], v: Value) -> bool {
        if on.is_empty() {
            return self.send_device_json(v);
        }
        let mut sent = false;
        for id in on {
            sent |= self.send_to(id, v.clone());
        }
        let desk = (!sent || on.iter().any(|b| b == crate::bots::DESK)) && self.send_desk(v);
        sent || desk
    }
    /// Where something asked for just now belongs: on the bot it was asked on (and, with only the one bot, the companion too).
    pub fn send_asked(&self, v: Value) -> bool {
        match crate::bots::asker() {
            Some(a) if !crate::companions::is(&a) && crate::bots::several() => self.send_to(&a, v),
            _ => self.send_device_json(v),
        }
    }
    /// Is anything there that can show what's for these?
    pub fn anyone(&self, on: &[String]) -> bool {
        self.desk_here() || self.boards.lock().unwrap().iter().any(|b| on.is_empty() || on.contains(&b.id))
    }
    /// What's private: to the bots that may show it, and the companion.
    pub fn send_private(&self, on: &[String], v: Value) -> bool {
        let on: Vec<String> = crate::bots::all().into_iter().filter(|b| b.private && (on.is_empty() || on.contains(&b.id))).map(|b| b.id).collect();
        let mut sent = false;
        for id in &on {
            sent |= self.send_to(id, v.clone());
        }
        sent
    }
    /// One of them is there, or the companion.
    pub fn anyone_permits(&self) -> bool {
        self.desk_here() || crate::bots::all().iter().any(crate::bots::can_permit)
    }
    /// A question for the bots that may answer Allow or Deny, and the companion.
    pub fn send_permit(&self, v: Value) -> bool {
        let mut sent = false;
        // (taking it away again goes to any that may have had it)
        for b in crate::bots::all().iter().filter(|b| if v["on"] == false { b.permit } else { crate::bots::can_permit(b) }) {
            sent |= self.send_to(&b.id, v.clone());
        }
        self.send_desk(v) || sent
    }
    /// A sign-in code, or that it's done with: only the first bot and the companion ever show one, not those in other rooms.
    pub fn send_code(&self, v: Value, companion: bool) -> bool {
        // (a bot with no screen has nowhere to show it)
        let blind = self.board(crate::bots::MAIN).is_some_and(|b| b["settings"]["parts"]["screen"] == "none");
        let sent = !blind && self.send_to(crate::bots::MAIN, v.clone());
        companion && self.send_desk(v) || sent
    }
    /// End this bot's link; one that still may connect does so again.
    pub fn close_board(&self, id: &str) {
        self.boards.lock().unwrap().iter().filter(|b| b.id == id).for_each(Board::end);
    }
    /// The board's face style and eye colour, as a message for the companion.
    pub(crate) fn board_look(&self) -> Option<Value> {
        let d = self.settings();
        d["theme"].is_number().then(|| json!({"t": "set", "theme": d["theme"], "eye": d["eye"]}))
    }
    /// What the companion last said its settings are; while it's off, what it saved.
    pub(crate) fn desk_settings(&self) -> Value {
        self.desk_settings_of(&self.lead_desk().unwrap_or_else(|| crate::companions::main_id(&self.cfg())))
    }
    pub(crate) fn desk_settings_of(&self, id: &str) -> Value {
        let mut l = self.desk_state.lock().unwrap();
        let s = l.entry(id.into()).or_default();
        if s.is_null() {
            *s = std::fs::read_to_string(self.path.with_file_name(crate::companions::file("desktop", id))).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(json!({}));
        }
        s.clone()
    }
    /// What this one said its settings are is out of date: they're read from its file again.
    pub(crate) fn forget_desk(&self, id: &str) {
        self.desk_state.lock().unwrap().remove(id);
    }
    /// What the one that leads has said, if it has said anything.
    pub(crate) fn lead_state(&self) -> Value {
        self.lead_desk().and_then(|id| self.desk_state.lock().unwrap().get(&id).cloned()).unwrap_or_default()
    }
    /// The Companions that are connected.
    pub fn desk_ids(&self) -> Vec<String> {
        self.desks.lock().unwrap().iter().map(|d| d.id.clone()).collect()
    }
    /// The Main Companion, or while it's away the next one there.
    pub fn lead_desk(&self) -> Option<String> {
        let main = crate::companions::main_id(&self.cfg());
        let l = self.desks.lock().unwrap();
        l.iter().find(|d| d.id == main).or(l.first()).map(|d| d.id.clone())
    }
    /// The one whose window is there to be seen: that one, or the one with the box of the group it's in.
    pub fn box_desk(&self) -> Option<String> {
        self.lead_desk().map(|id| crate::companions::host_of(&id).unwrap_or(id))
    }
    /// Where a message for the Companion goes: to the one it was asked on, else the main one. In a group, that's the one with
    /// the shared box.
    pub(crate) fn desk_tx(&self) -> Option<(String, mpsc::UnboundedSender<Message>)> {
        let here = |id: &String| self.desks.lock().unwrap().iter().find(|d| d.id == *id).map(|d| (d.id.clone(), d.tx.clone()));
        let asked = crate::bots::asker().filter(|a| crate::companions::is(a) && crate::companions::several()).map(|a| crate::companions::host_of(&a).unwrap_or(a));
        asked.as_ref().and_then(here).or_else(|| self.box_desk().as_ref().and_then(here))
    }
    pub(crate) fn send_desk_to(&self, id: &str, v: Value) -> bool {
        self.desks.lock().unwrap().iter().find(|d| d.id == id).is_some_and(|d| d.tx.send(Message::text(v.to_string())).is_ok())
    }
    /// The way to one of the Companions.
    pub(crate) fn desk_way(&self, id: &str) -> Option<mpsc::UnboundedSender<Message>> {
        self.desks.lock().unwrap().iter().find(|d| d.id == id).map(|d| d.tx.clone())
    }
    /// To every Companion.
    pub(crate) fn send_desks(&self, v: Value) -> bool {
        self.send_desk_raw(Message::text(v.to_string()))
    }
    /// The bridge is stopping: every Companion is told to close, and this waits until they've all gone, so none is left
    /// on the desktop cut off. Not for ever: one that's stuck doesn't keep the bridge from stopping.
    pub(crate) fn close_desks(&self) {
        crate::desk::STOPPING.store(true, std::sync::atomic::Ordering::Relaxed);
        self.send_desks(serde_json::json!({"t": "desk_set", "quit": true}));
        let till = std::time::Instant::now() + std::time::Duration::from_secs(3);
        // (the first wait is for the message to leave; after that, a Companion that has hung up has had it)
        std::thread::sleep(std::time::Duration::from_millis(300));
        while !self.desks.lock().unwrap().is_empty() && std::time::Instant::now() < till {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    /// How it's to start up and shut down: the companion keeps that, and the bot has it too.
    pub(crate) fn tell_bot_shows(&self) {
        if let Some(show) = shows_of(&self.desk_settings()) {
            for id in crate::bots::ids() {
                let mut show = show.clone();
                if crate::taskgroups::is_calm(&id) {
                    (show["start"], show["stop"]) = (json!(false), json!(false));
                }
                self.send_to(&id, json!({"t": "shows", "show": show}));
            }
        }
    }
    /// What it does with nothing going on: the same for all, but for bots in a task group with Only Project Animations.
    pub(crate) fn tell_idle(&self) {
        let cfg = self.cfg();
        self.send_desk(json!({"t": "idle", "idle": cfg.idle.told()}));
        for id in crate::bots::ids() {
            self.send_to(&id, json!({"t": "idle", "idle": crate::bots::cfg_for(&id, cfg.clone()).idle.told()}));
        }
    }
    pub fn desk_gone(&self, n: u64) {
        let mut l = self.desks.lock().unwrap();
        let was = l.len();
        l.retain(|d| d.n != n);
        if l.len() != was {
            drop(l);
            crate::companions::tell();
            self.event(json!({"k": "state"}));
        }
    }
    /// Messages only the desktop DeskBudai sends. Returns whether this was one.
    pub fn desk_message(&self, id: &str, msg: &Value) -> bool {
        match msg["t"].as_str() {
            Some("desk_state") => {
                let was = self.desk_state.lock().unwrap().insert(id.into(), msg.clone()).unwrap_or_default();
                if shows_of(&was) != shows_of(msg) && self.lead_desk().as_deref() == Some(id) {
                    self.tell_bot_shows();
                }
                crate::companions::tell();
                self.event(json!({"k": "state"}));
            }
            Some("desk_hide") => {
                info!("Windows Companion hidden");
                if let Err(e) = crate::companions::show(id, false) {
                    warn!("couldn't save that: {e:#}");
                }
            }
            // all of them off, each still marked as it was
            Some("desk_shut") => {
                info!("Windows Companions shut down");
                if let Err(e) = self.save(&json!({"desktop": {"on": false}})) {
                    warn!("couldn't save that: {e:#}");
                }
            }
            Some("group") => crate::companions::from_desk(id, msg),
            Some("desk_open") => open_window(self.app_port),
            // something was ticked, closed or made small on the desktop
            Some("desk_note") => crate::notes::from_desk(msg),
            // a button on something shown in the chat box, and the sound that goes with a film there
            Some("news_tap") => crate::news::tapped(msg),
            Some("film_sound") => crate::news::film_sound(id, msg),
            // a link in an answer was clicked
            Some("desk_url") => match crate::aicontrol::web_address(msg["url"].as_str().unwrap_or("")) {
                Some(u) => {
                    if let Err(e) = open::that(u) {
                        warn!("couldn't open a link: {e}");
                    }
                }
                None => warn!("that link isn't a web address"),
            },
            // the board's own reports: the app shows the board's
            Some("settings" | "sys" | "ota") => {}
            _ => return false,
        }
        true
    }
    pub(crate) fn send_desk(&self, v: Value) -> bool {
        if EVERY_DESK.contains(&v["t"].as_str().unwrap_or("")) {
            return self.send_desks(v);
        }
        self.desk_tx().is_some_and(|(id, tx)| !crate::quiet::lets(&id, &v) || tx.send(Message::text(v.to_string())).is_ok())
    }
    /// Which bot or Companion this is the way to.
    pub(crate) fn whose(&self, tx: &mpsc::UnboundedSender<Message>) -> Option<String> {
        let bot = self.boards.lock().unwrap().iter().find(|b| b.tx.same_channel(tx)).map(|b| b.id.clone());
        bot.or_else(|| self.desks.lock().unwrap().iter().find(|d| d.tx.same_channel(tx)).map(|d| d.id.clone()))
    }

    /// Bot `id` connected; `n` tells this connection apart from later ones.
    pub fn device_connected(&self, n: u64, id: &str, (tx, over): (mpsc::UnboundedSender<Message>, tokio::sync::watch::Sender<bool>), peer: String, sealed: bool) {
        {
            let mut l = self.boards.lock().unwrap();
            // it's back before its old link is known to be gone
            l.retain(|b| {
                if b.id == id {
                    b.end();
                }
                b.id != id
            });
            l.push(Board { n, id: id.into(), tx, over, peer, sealed, since: std::time::Instant::now(), settings: Value::Null, timer: None });
        }
        crate::bots::arrived(id);
        self.tell_bot_mic();
        self.event(json!({"k": "state"}));
    }

    /// A wireless update is being sent to this bot.
    pub fn updating(&self, id: &str) -> bool {
        self.ota.lock().unwrap().as_ref().is_some_and(|o| o.0 == id)
    }
    pub fn device_gone(&self, n: u64) {
        let mut l = self.boards.lock().unwrap();
        let Some(i) = l.iter().position(|b| b.n == n) else { return };
        let id = l.swap_remove(i).id;
        drop(l);
        crate::bots::left(&id);
        self.tell_bot_mic();
        self.event(json!({"k": "state"}));
    }

    /// Messages from the bot meant for the app: its settings, and wireless update progress.
    /// Returns true if the message was one of those.
    pub fn device_message(&self, n: u64, msg: &Value) -> bool {
        let mine = |f: &mut dyn FnMut(&mut Board, bool)| {
            let mut l = self.boards.lock().unwrap();
            let first = lead(&l).is_some_and(|b| b.n == n);
            if let Some(b) = l.iter_mut().find(|b| b.n == n) {
                f(b, first);
            }
        };
        match msg["t"].as_str() {
            Some("settings") => {
                // keep the bot's own stats (they come separately) with its settings
                let mut m = msg.clone();
                let before = self.board_look();
                let (mut id, mut first) = (String::new(), false);
                mine(&mut |b, f| {
                    if !b.settings["sys"].is_null() {
                        m["sys"] = b.settings["sys"].clone();
                    }
                    b.settings = m.clone();
                    (id, first) = (b.id.clone(), f);
                });
                if let Some(v) = m["version"].as_str().filter(|_| !id.is_empty()) {
                    crate::bots::on_version(&id, v, m["uid"].as_str().unwrap_or(""), crate::boards::of(&m));
                }
                if first {
                    self.tell_bot_mic();
                    // the companion keeps looking like the board (unless it has a look of its own)
                    if let Some(look) = self.board_look().filter(|l| Some(l) != before.as_ref()) {
                        self.send_desk(look);
                    }
                    self.event(json!({"k": "settings", "settings": m}));
                }
                self.event(json!({"k": "bot", "id": id, "settings": m}));
                crate::links::tell(); // (it has said whether it has a screen)
                true
            }
            Some("sys") => {
                // the bot's own stats (CPU, memory, storage, Wi-Fi), for the app's preview
                let mut who = None;
                mine(&mut |b, first| {
                    if b.settings.is_object() {
                        b.settings["sys"] = msg.clone();
                        if first {
                            self.event(json!({"k": "settings", "settings": b.settings}));
                        }
                        self.event(json!({"k": "bot", "id": b.id, "settings": b.settings}));
                        who = Some(b.id.clone());
                    }
                });
                if let Some(id) = who {
                    crate::bots::battery(&id, msg);
                }
                true
            }
            Some("ota") => {
                let mut id = String::new();
                mine(&mut |b, _| id = b.id.clone());
                if let Some((_, tx)) = self.ota.lock().unwrap().as_ref().filter(|(w, _)| *w == id) {
                    let _ = tx.send(msg.clone());
                }
                true
            }
            _ => false,
        }
    }

    /// To this bot only: pieces of a wireless update.
    pub(crate) fn send_piece(&self, id: &str, m: Message) -> bool {
        self.boards.lock().unwrap().iter().find(|b| b.id == id).is_some_and(|b| b.tx.send(m).is_ok())
    }

    /// Sounds and the like, to every bot connected and the companion. True if there was one.
    /// The cover of what's playing: to the companion, and the bots that may show it.
    pub(crate) fn send_cover(&self, m: Message) {
        self.send_desk_raw(m.clone());
        for b in self.boards.lock().unwrap().iter().filter(|b| crate::bots::live(&b.id).is_some_and(|x| x.playing)) {
            let _ = b.tx.send(m.clone());
        }
    }
    pub(crate) fn send_desk_raw(&self, m: Message) -> bool {
        self.desks.lock().unwrap().iter().fold(false, |sent, d| d.tx.send(m.clone()).is_ok() | sent)
    }
    /// To every bot connected that may have it.
    pub(crate) fn send_boards(&self, v: &Value) -> bool {
        self.boards.lock().unwrap().iter_mut().fold(false, |sent, b| b.send(v) | sent)
    }

    pub(crate) fn send_device_json(&self, v: Value) -> bool {
        let board = self.send_boards(&v);
        let desk = for_desk(&v, board).is_some_and(|d| self.send_desk(d));
        board || desk
    }

    /// Show the button page with this title, wherever there is one (the bot's and the companion's can differ).
    pub(crate) fn show_titled(&self, title: &str) -> bool {
        let cfg = self.cfg();
        let msg = |pages: &[crate::Page]| pages.iter().position(|p| p.title == title && p.in_full()).map(|i| json!({"t": "show", "page": format!("p{i}")}));
        let only = crate::bots::asker().filter(|a| !crate::companions::is(a) && crate::bots::several());
        let mut board = false;
        for id in crate::bots::ids().iter().filter(|id| only.as_ref().is_none_or(|o| o == *id)) {
            board |= msg(&crate::bots::cfg_for(id, cfg.clone()).pages).is_some_and(|m| self.send_to(id, m));
        }
        if only.is_some() {
            return board;
        }
        let desk = msg(cfg.desk_pages().unwrap_or(&cfg.pages)).is_some_and(|m| self.send_desk(m));
        board || desk
    }

    // ---------------------------------------------------------------- config ---

    /// What the app window shows: everything but secrets.
    pub fn bot_connected(&self) -> bool {
        self.bot_here()
    }
    pub fn desk_here(&self) -> bool {
        !self.desks.lock().unwrap().is_empty()
    }

    pub(crate) fn state(&self) -> Value {
        let cfg = self.cfg();
        let raw = self.raw.lock().unwrap().clone();
        let connected = self.bot_here();
        let peer = lead(&self.boards.lock().unwrap()).map(|b| b.peer.clone()).unwrap_or_default();
        let voices = crate::voices::installed();
        let voice = crate::voices::current_model(&cfg.voice.tts).and_then(|m| m.file_name().map(|f| f.to_string_lossy().into_owned())).unwrap_or_default();
        let needs_migrate = voices.iter().any(|v| v["in_voices_dir"] == false);
        json!({
            "connected": connected,
            "mcp": crate::mcp::state(),
            "routines": crate::routines::in_use(),
            "tasks": {"any": crate::taskgroups::any(), "open": crate::taskgroups::waiting()},
            "peer": peer,
            "bots": crate::bots::state(),
            "desktop": {"supported": crate::desk::SUPPORTED, "on": cfg.desktop.on, "connected": self.desk_here(), "state": self.desk_settings(), "companions": crate::companions::state(&cfg),
                "dark_stickies": cfg.desktop.dark_stickies, "own_pages": cfg.desk_pages().is_some(), "pages": raw["desktop"].get("pages").cloned().unwrap_or(json!([])), "layout": layout_json(&cfg.for_desk())},
            "name": cfg.bot_name(),
            "studio": crate::studio::state(),
            "focus": crate::focus::state(),
            "meeting": crate::meeting::state(),
            "quiet": crate::quiet::state(),
            "day": crate::day::settings(&cfg.day),
            "idle": {"every": cfg.idle.every, "many": cfg.idle.many, "play_every": cfg.idle.play_every, "pace": cfg.idle.pace, "off": cfg.idle.off},
            "keyboard": crate::keyboard::state(&cfg),
            "sounds": crate::sounds::state(&cfg),
            "ask": crate::askall::state(&cfg),
            "pictures": crate::pics::state(&cfg),
            "links": crate::links::state(&cfg),
            "doors": crate::doors::state(),
            "taps": {"on": cfg.taps.on, "double": cfg.taps.double, "triple": cfg.taps.triple, "hold": cfg.taps.hold, "testing": crate::taps::testing(), "firm": cfg.taps.firm},
            "breaks": {"on": cfg.breaks.on, "every": cfg.breaks.every, "away": cfg.breaks.away},
            "permit": crate::permit::state(),
            "party": crate::party::state(),
            "upgrade": if crate::UPGRADES.contains(&cfg.party.upgrade.as_str()) { cfg.party.upgrade.as_str() } else { "surprise" },
            "upgrade_sound": cfg.party.upgrade_sound,
            "device": self.settings(),
            "pages": raw.get("pages").cloned().unwrap_or(json!([])),
            "layout": layout_json(&cfg),
            "bot_pages": raw["bot_pages"].as_object().map(|m| m.iter().map(|(id, o)| {
                let mut shown = (*cfg).clone();
                if let Some(o) = cfg.bot_pages.get(id) {
                    (shown.pages, shown.layout) = (o.pages.clone().unwrap_or_default(), o.layout.clone());
                }
                (id.clone(), json!({"own_pages": o["own_pages"] == true, "pages": o["pages"], "layout": layout_json(&shown)}))
            }).collect::<serde_json::Map<_, _>>()).unwrap_or_default(),
            "may": crate::may::state(&cfg),
            "comfy": crate::comfy::state(&cfg),
            "voice": {
                "speak": cfg.voice.speak,
                "questions_with": if cfg.voice.questions_with == "whisper" { "whisper" } else { "parakeet" },
                "parakeet": crate::parakeet::installed(),
                "parakeet_ask": crate::parakeet::installed() && !crate::parakeet::shielded(),
                "commands": cfg.voice.commands,
                "quiet_controls": cfg.voice.quiet_controls,
                "ai_control": cfg.voice.ai_control,
                "pace": cfg.voice.pace,
                "languages": cfg.voice.languages,
                "other_languages": crate::voices::other_languages(&cfg.voice.tts),
                "windows_languages": crate::winvoice::languages(),
                "uses_pc": cfg.voice.uses_pc(),
                "output": cfg.voice.output,
                "mix": cfg.voice.mix,
                "pc_device": cfg.voice.pc_device,
                "pc_volume": cfg.voice.pc_volume,
                "voices": voices,
                "voice": voice,
                "voices_dir": crate::voices::dir().to_string_lossy(),
                "needs_migrate": needs_migrate,
                "tts": !cfg.voice.tts.is_empty(),
                "wake_available": cfg.voice.wake_word && !cfg.voice.stt.is_empty(),
                "wake_phrase": cfg.voice.wake_phrase,
            },
            "view": {"mode": cfg.view.mode, "extras": cfg.view.extras, "warned": cfg.view.warned},
            "app": {
                "serial_port": cfg.app.serial_port,
                "fw_dir": cfg.app.fw_dir,
                "bridge_dir": cfg.app.bridge_dir,
                "setup_done": cfg.app.setup_done,
                "setup_for": cfg.app.setup_for,
                "check_updates": cfg.app.check_updates,
            },
            "presence": {"sleep_with_pc": cfg.presence.sleep_with_pc, "follow_apps": cfg.presence.follow_apps, "away_min": cfg.presence.away_min},
            "spotify": {"client_id": cfg.spotify.client_id, "show_song": cfg.spotify.show_song},
            "job": *self.job.lock().unwrap(),
            "progress": crate::progress::state(),
            "ai": ai_state(&cfg, self),
            "icons": &ICONS[..],
            "bridge_version": env!("CARGO_PKG_VERSION"),
            "source": has_source(),
            "autostart": autostart(),
            "update": *self.update.lock().unwrap(),
            "bundle": bundle().map(|b| b.2),
            // the firmware the bot should be on: the ready-made one, or the source's version
            "fw_target": fw_target(),
            "boot": boot_id(),
            "page_id": page_id(),
            "windows": cfg!(windows),
        })
    }

    /// Apply a change from the app to the config file, check it, save it, and tell the bot.
    pub(crate) fn save(&self, change: &Value) -> Result<()> {
        let saving = self.saving();
        let mut raw = self.raw.lock().unwrap().clone();
        if let Some(p) = change.get("pages") {
            check_pages(p)?;
            raw["pages"] = p.clone();
        }
        if let Some(l) = change.get("layout") {
            let n = raw["pages"].as_array().map_or(0, |a| a.len());
            raw["layout"] = check_layout(l, n)?;
            raw["layout"]["usage_known"] = json!(true);
            raw["layout"]["system_known"] = json!(true);
            raw["layout"]["tasks_known"] = json!(crate::taskgroups::any() || self.cfg().layout.as_ref().is_some_and(|l| l.tasks_known));
        } else if change.get("pages").is_some() {
            // pages were added or removed: keep the layout's page numbers valid
            let n = raw["pages"].as_array().map_or(0, |a| a.len());
            if let Some(l) = raw.get("layout").cloned().filter(|l| !l.is_null()) {
                let known = l["usage_known"].as_bool().unwrap_or(false);
                let sys_known = l["system_known"].as_bool().unwrap_or(false);
                raw["layout"] = check_layout(&l, n)?;
                raw["layout"]["usage_known"] = json!(known);
                raw["layout"]["system_known"] = json!(sys_known);
                raw["layout"]["tasks_known"] = json!(l["tasks_known"] == true);
            }
        }
        for (id, d) in change["bot_pages"].as_object().into_iter().flatten() {
            if !raw["bot_pages"].is_object() {
                raw["bot_pages"] = json!({});
            }
            if d.is_null() {
                raw["bot_pages"].as_object_mut().expect("just made").remove(id);
                continue;
            }
            if crate::bots::get(id).is_none() {
                bail!("that bot isn't here any more");
            }
            if !raw["bot_pages"][id].is_object() {
                raw["bot_pages"][id] = json!({});
            }
            own_pages(&mut raw, "bot_pages", Some(id), d, layout_json(&self.cfg()))?;
        }
        if let Some(v) = change.get("voice") {
            if !raw["voice"].is_object() {
                raw["voice"] = json!({});
            }
            if let Some(s) = v["speak"].as_str() {
                if !["voice", "all", "off"].contains(&s) {
                    bail!("unknown speak setting");
                }
                raw["voice"]["speak"] = json!(s);
            }
            if let Some(s) = v["questions_with"].as_str() {
                if !["parakeet", "whisper"].contains(&s) {
                    bail!("unknown speech to text setting");
                }
                raw["voice"]["questions_with"] = json!(s);
            }
            if let Some(b) = v["ai_control"].as_bool() {
                raw["voice"]["ai_control"] = json!(b);
            }
            if let Some(b) = v["quiet_controls"].as_bool() {
                raw["voice"]["quiet_controls"] = json!(b);
            }
            if let Some(b) = v["commands"].as_bool() {
                raw["voice"]["commands"] = json!(b);
            }
            if let Some(p) = v["pace"].as_f64() {
                raw["voice"]["pace"] = json!(((p.clamp(0.5, 1.6)) * 100.0).round() / 100.0);
            }
            if let Some(b) = v["languages"].as_bool() {
                raw["voice"]["languages"] = json!(b);
            }
            if let Some(o) = v["output"].as_str() {
                if !["bot", "pc", "mixed", "both"].contains(&o) {
                    bail!("unknown sound output");
                }
                raw["voice"]["output"] = json!(o);
            }
            if let Some(m) = v["mix"].as_object() {
                for (k, val) in m {
                    let ok_k = ["speech", "listen", "alerts"].contains(&k.as_str());
                    let val = val.as_str().unwrap_or("");
                    if !ok_k || !["bot", "pc", "both"].contains(&val) {
                        bail!("unknown sound output");
                    }
                    raw["voice"]["mix"][k] = json!(val);
                }
            }
            if let Some(d) = v["pc_device"].as_str() {
                if d.len() > 200 {
                    bail!("device name too long");
                }
                raw["voice"]["pc_device"] = json!(d);
            }
            if let Some(p) = v["pc_volume"].as_f64() {
                raw["voice"]["pc_volume"] = json!(((p.clamp(0.0, 2.0)) * 100.0).round() / 100.0);
            }
            if let Some(w) = v["wake_phrase"].as_str() {
                let w = w.trim();
                crate::own::phrase_ok(w)?;
                raw["voice"]["wake_phrase"] = json!(w);
            }
            if let Some(name) = v["voice"].as_str() {
                let tts: Vec<String> = serde_json::from_value(raw["voice"]["tts"].clone()).unwrap_or_default();
                raw["voice"]["tts"] = json!(crate::voices::with_voice(&tts, name)?);
            }
        }
        let was = self.cfg();
        let old_platform = was.ai.platform.clone();
        if let Some(a) = change.get("ai") {
            if !raw["ai"].is_object() {
                raw["ai"] = serde_json::to_value(AiView::from(&self.cfg().ai))?;
            }
            if let Some(p) = a["platform"].as_str() {
                if !crate::ai::PLATFORMS.iter().any(|(k, _)| *k == p) {
                    bail!("unknown AI platform");
                }
                raw["ai"]["platform"] = json!(p);
            }
            for (p, _) in crate::ai::PLATFORMS {
                let Some(c) = a.get(p) else { continue };
                // (one that isn't in the file yet starts as it is now)
                let mut cur: crate::PlatCfg = serde_json::from_value(raw["ai"][p].clone()).unwrap_or_else(|_| self.cfg().ai.get(p));
                if cur.via.is_empty() {
                    cur.via = crate::ai::ways(p)[0].into();
                }
                if let Some(v) = c["via"].as_str() {
                    if !crate::ai::ways(p).contains(&v) {
                        bail!("{} can't be used that way", crate::ai::display_name(p));
                    }
                    cur.via = v.into();
                }
                if let Some(m) = c["model"].as_str() {
                    let m = m.trim();
                    if m.len() > 80 || !m.chars().all(|ch| ch.is_ascii_alphanumeric() || "._:/-[]".contains(ch)) {
                        bail!("that doesn't look like a model name");
                    }
                    cur.model = m.into();
                }
                if let Some(e) = c["effort"].as_str() {
                    let via = if cur.via.is_empty() { "cli" } else { cur.via.as_str() };
                    if !e.is_empty() && !crate::ai::efforts(p, via).contains(&e) {
                        bail!("that effort level isn't offered there");
                    }
                    cur.effort = e.into();
                }
                raw["ai"][p] = serde_json::to_value(&cur)?;
            }
            if a["local"].is_object() {
                crate::ollama::save(&mut raw, &a["local"])?;
            }
            if let Some(b) = change["ai"]["keep_ready"].as_bool() {
                raw["ai"]["keep_ready"] = json!(b);
            }
        }
        if let Some(p) = change.get("presence") {
            if !raw["presence"].is_object() {
                raw["presence"] = json!({});
            }
            if let Some(b) = p["sleep_with_pc"].as_bool() {
                raw["presence"]["sleep_with_pc"] = json!(b);
            }
            if let Some(b) = p["follow_apps"].as_bool() {
                raw["presence"]["follow_apps"] = json!(b);
            }
            if let Some(m) = p["away_min"].as_u64() {
                raw["presence"]["away_min"] = json!(m.clamp(1, 120));
            }
        }
        if let Some(sp) = change.get("spotify") {
            if !raw["spotify"].is_object() {
                raw["spotify"] = json!({});
            }
            if let Some(id) = sp["client_id"].as_str() {
                let id = id.trim();
                if id.len() > 64 || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
                    bail!("a Spotify Client ID is letters and numbers, like 1a2b3c… (32 of them)");
                }
                if raw["spotify"]["client_id"].as_str() != Some(id) {
                    // a different Spotify app: the old sign-in belongs to the old one
                    let _ = crate::spotify::sign_out();
                }
                raw["spotify"]["client_id"] = json!(id);
            }
            if let Some(b) = sp["show_song"].as_bool() {
                raw["spotify"]["show_song"] = json!(b);
            }
            if let Some(b) = sp["now_playing"].as_bool() {
                raw["spotify"]["now_playing"] = json!(b);
            }
            if let Some(b) = sp["marquee_always"].as_bool() {
                raw["spotify"]["marquee_always"] = json!(b);
            }
        }
        if let Some(d) = change.get("discord") {
            if let Some(id) = d["client_id"].as_str() {
                let id = id.trim();
                if id.len() > 24 || !id.chars().all(|c| c.is_ascii_digit()) {
                    bail!("a Discord Client ID is a long number, like 1234567890123456789");
                }
                if raw["discord"]["client_id"].as_str() != Some(id) {
                    let _ = crate::discord::disconnect();
                }
                if !raw["discord"].is_object() {
                    raw["discord"] = json!({});
                }
                raw["discord"]["client_id"] = json!(id);
            }
        }
        if let Some(h) = change.get("home_assistant") {
            if let Some(url) = h["url"].as_str() {
                let url = url.trim().trim_end_matches('/');
                if !url.is_empty() && !(url.starts_with("http://") || url.starts_with("https://")) {
                    bail!("the Home Assistant address starts with http:// or https://, like http://homeassistant.local:8123");
                }
                if !raw["home_assistant"].is_object() {
                    raw["home_assistant"] = json!({});
                }
                raw["home_assistant"]["url"] = json!(url);
            }
        }
        if let Some(g) = change.get("github") {
            if !raw["github"].is_object() {
                raw["github"] = json!({});
            }
            if let Some(r) = g["repo"].as_str() {
                let r = r.trim().trim_start_matches("https://github.com/").trim_end_matches('/');
                if !r.is_empty() && (r.split('/').count() != 2 || !r.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c))) {
                    bail!("the repository is owner/name, like Carnagemetal/DeskBudai");
                }
                raw["github"]["repo"] = json!(r);
            }
            for k in ["watch_builds", "celebrate", "needs_you"] {
                if let Some(b) = g[k].as_bool() {
                    raw["github"][k] = json!(b);
                }
            }
        }
        if let Some(n) = change["name"].as_str() {
            let n = crate::config::tidy_name(n);
            if n != raw["name"].as_str().unwrap_or("") && crate::askall::taken(&n) {
                bail!("\u{201c}{n}\u{201d} is for asking your AIs: choose another name");
            }
            raw["name"] = json!(n);
        }
        if let Some(st) = change.get("studio") {
            if !raw["studio"].is_object() {
                raw["studio"] = json!({});
            }
            if let Some(b) = st["auto"].as_bool() {
                raw["studio"]["auto"] = json!(b);
            }
            if let Some(b) = st["bar"].as_bool() {
                raw["studio"]["bar"] = json!(b);
            }
            if let Some(a) = st["apps"].as_array() {
                let list: Vec<String> = a.iter().filter_map(|x| x.as_str()).map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty() && x.len() <= 80).take(20).collect();
                raw["studio"]["apps"] = json!(list);
            }
        }
        for sect in ["may", "comfy", "day", "focus", "meeting", "breaks", "idle", "media", "permit", "obs", "truenas", "render", "party", "taps", "keyboard"] {
            if change.get(sect).is_some() && !raw[sect].is_object() {
                raw[sect] = json!({});
            }
        }
        if let Some(d) = change.get("day") {
            if let Some(p) = d["place"].as_str() {
                let (lat, lon) = (d["lat"].as_f64().unwrap_or(0.0), d["lon"].as_f64().unwrap_or(0.0));
                if p.chars().count() > 80 || !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
                    bail!("that place doesn't look right");
                }
                raw["day"]["place"] = json!(p);
                raw["day"]["lat"] = json!(lat);
                raw["day"]["lon"] = json!(lon);
            }
            if let Some(n) = d["nudge"].as_u64() {
                raw["day"]["nudge"] = json!(n.min(120));
            }
            for k in ["morning", "say", "rain", "face"] {
                if let Some(b) = d[k].as_bool() {
                    raw["day"][k] = json!(b);
                }
            }
        }
        if let Some(b) = change["day"].get("brief") {
            crate::day::save_brief(&mut raw["day"], b)?;
        }
        if let Some(q) = change.get("quiet") {
            crate::quiet::save(&mut raw, q)?;
        }
        if let Some(b) = change.get("backup") {
            crate::backup::save(&mut raw, b)?;
        }
        if let Some(f) = change.get("focus") {
            for (k, most) in [("work", 180), ("rest", 60), ("long", 120), ("rounds", 12)] {
                if let Some(n) = f[k].as_u64() {
                    raw["focus"][k] = json!(n.clamp(1, most));
                }
            }
        }
        if let Some(b) = change["focus"]["quiet"].as_bool() {
            raw["focus"]["quiet"] = json!(b);
        }
        if let Some(b) = change["focus"]["alarms"].as_bool() {
            raw["focus"]["alarms"] = json!(b);
        }
        for k in ["auto", "hold", "pause_wake"] {
            if let Some(b) = change["meeting"][k].as_bool() {
                raw["meeting"][k] = json!(b);
            }
        }
        if let Some(i) = change.get("idle") {
            for (k, least, most) in [("every", 10, 600), ("many", 1, 4), ("play_every", 1, 60), ("pace", 50, 200)] {
                if let Some(n) = i[k].as_u64() {
                    raw["idle"][k] = json!(n.clamp(least, most));
                }
            }
            if let Some(l) = i["off"].as_array() {
                let known = |x: &&str| crate::config::IDLES.contains(x) || crate::config::PLAYS.contains(x);
                raw["idle"]["off"] = json!(l.iter().filter_map(|x| x.as_str()).filter(known).collect::<std::collections::BTreeSet<_>>());
            }
        }
        if let Some(a) = change.get("ask") {
            crate::askall::save(&mut raw, a)?;
        }
        if let Some(p) = change.get("pictures") {
            crate::pics::save(&mut raw, p)?;
        }
        if let Some(l) = change.get("links") {
            crate::links::save(&mut raw, l)?;
        }
        if let Some(on) = change["keyboard"]["on"].as_bool() {
            raw["keyboard"]["on"] = json!(on);
        }
        if let Some(t) = change.get("taps") {
            if let Some(on) = t["on"].as_bool() {
                raw["taps"]["on"] = json!(on);
            }
            for k in ["double", "triple", "hold"] {
                if let Some(what) = t[k].as_str() {
                    if !crate::taps::known(what, k == "hold") {
                        bail!("that can't be done by a tap or a hold");
                    }
                    raw["taps"][k] = json!(what);
                }
            }
            if let Some(n) = t["firm"].as_u64() {
                raw["taps"]["firm"] = json!(n.clamp(1, 3));
            }
        }
        if let Some(b) = change.get("breaks") {
            if let Some(on) = b["on"].as_bool() {
                raw["breaks"]["on"] = json!(on);
            }
            for (k, least, most) in [("every", 10, 240), ("away", 1, 60)] {
                if let Some(n) = b[k].as_u64() {
                    raw["breaks"][k] = json!(n.clamp(least, most));
                }
            }
        }
        if let Some(b) = change["permit"]["on"].as_bool() {
            raw["permit"]["on"] = json!(b);
        }
        if let Some(b) = change["permit"]["app_alert"].as_bool() {
            raw["permit"]["app_alert"] = json!(b);
        }
        for k in ["jellyfin_url", "plex_url"] {
            if let Some(u) = change["media"][k].as_str() {
                let u = u.trim().split(['?', '#']).next().unwrap_or("").trim_end_matches('/').trim_end_matches("/web/index.html").trim_end_matches("/web");
                let u = if u.is_empty() || u.contains("://") { u.to_string() } else { format!("http://{u}") };
                let host = u.strip_prefix("http://").or(u.strip_prefix("https://"));
                if !u.is_empty() && (u.len() > 200 || u.contains('@') || u.chars().any(|c| c.is_whitespace() || c.is_control()) || host.is_none_or(|h| h.is_empty() || h.starts_with('/'))) {
                    bail!("that address doesn't look right: it's like http://192.168.1.10:{}", if k == "plex_url" { 32400 } else { 8096 });
                }
                raw["media"][k] = json!(u);
                crate::tv::poke();
            }
        }
        for k in ["jellyfin_user", "plex_user"] {
            if let Some(u) = change["media"][k].as_str() {
                raw["media"][k] = json!(u.chars().filter(|c| !c.is_control()).take(100).collect::<String>());
                crate::watch::NP_POKE.notify_one();
            }
        }
        if let Some(s) = change["media"]["source"].as_str() {
            if s.is_empty() || s.len() > 200 || s.chars().any(char::is_control) {
                bail!("that app's name doesn't look right");
            }
            raw["media"]["source"] = json!(s);
            crate::watch::NP_POKE.notify_one();
        }
        if let Some(m) = change.get("may") {
            for k in crate::may::KEYS {
                if let Some(v) = m[k].as_str() {
                    if !["ask", "always", "never"].contains(&v) {
                        bail!("that's Ask First, Always or Never");
                    }
                    raw["may"][k] = json!(v);
                }
            }
        }
        if let Some(c) = change.get("comfy") {
            if let Some(b) = c["on"].as_bool() {
                raw["comfy"]["on"] = json!(b);
            }
            if let Some(a) = c["addr"].as_str() {
                raw["comfy"]["addr"] = json!(crate::comfy::address(if a.trim().is_empty() { "127.0.0.1:8188" } else { a })?);
            }
            if let Some(m) = c["model"].as_str() {
                raw["comfy"]["model"] = json!(m.chars().filter(|c| !c.is_control()).take(200).collect::<String>());
            }
            if let Some(s) = c["shape"].as_str() {
                if !["square", "wide", "tall"].contains(&s) {
                    bail!("that isn't a shape");
                }
                raw["comfy"]["shape"] = json!(s);
            }
        }
        if let Some(o) = change.get("obs") {
            if let Some(b) = o["on"].as_bool() {
                raw["obs"]["on"] = json!(b);
            }
            if let Some(a) = o["addr"].as_str() {
                let a = a.trim().trim_start_matches("ws://").trim_end_matches('/');
                let a = if a.is_empty() { "127.0.0.1:4455".to_string() } else if a.contains(':') { a.to_string() } else { format!("{a}:4455") };
                if a.len() > 80 || !a.chars().all(|c| c.is_ascii_alphanumeric() || ".-_:".contains(c)) {
                    bail!("that address doesn't look right: on this PC it's 127.0.0.1:4455");
                }
                raw["obs"]["addr"] = json!(a);
            }
        }
        if let Some(t) = change.get("truenas") {
            if let Some(a) = t["addr"].as_str() {
                let a = a.trim();
                if a.starts_with("http://") {
                    bail!("TrueNAS has to be reached by https, or it cancels the API key: use its https address");
                }
                if raw["truenas"]["addr"].as_str().unwrap_or("") != a {
                    // another server, another certificate
                    raw["truenas"]["cert"] = json!("");
                }
                raw["truenas"]["addr"] = json!(a);
            }
            if let Some(u) = t["user"].as_str() {
                raw["truenas"]["user"] = json!(u.trim().chars().take(64).collect::<String>());
            }
            if let Some(c) = t["cert"].as_str() {
                raw["truenas"]["cert"] = json!(c);
            }
        }
        if let Some(b) = change["party"]["on"].as_bool() {
            raw["party"]["on"] = json!(b);
        }
        if let Some(u) = change["party"]["upgrade"].as_str() {
            if u != "surprise" && !crate::UPGRADES.contains(&u) {
                bail!("unknown update animation");
            }
            raw["party"]["upgrade"] = json!(u);
        }
        if let Some(b) = change["party"]["upgrade_sound"].as_bool() {
            raw["party"]["upgrade_sound"] = json!(b);
        }
        for (k, v) in change["party"]["choices"].as_object().into_iter().flatten() {
            let Some(v) = v.as_str().filter(|v| *v == "off" || crate::cheer::SOUNDS.contains(v)) else { bail!("unknown party sound") };
            if !crate::party::KINDS.iter().any(|x| x.0 == k) {
                bail!("unknown kind of celebration");
            }
            if !raw["party"]["choices"].is_object() {
                raw["party"]["choices"] = json!({});
            }
            raw["party"]["choices"][k] = json!(v);
        }
        if let Some(w) = change["party"]["words"].as_str() {
            raw["party"]["words"] = json!(w.trim().chars().take(400).collect::<String>());
        }
        if let Some(l) = change["party"]["days"].as_array() {
            let mut days: Vec<crate::DayOf> = serde_json::from_value(json!(l)).map_err(|_| anyhow!("give each day a name and a date"))?;
            days.iter_mut().for_each(|d| d.name = d.name.trim().chars().take(60).collect());
            days.retain(|d| !d.name.is_empty() && chrono::NaiveDate::from_ymd_opt(2028, d.month, d.day).is_some());
            days.truncate(500);
            days.sort_by_key(|d| (d.month, d.day));
            raw["party"]["days"] = serde_json::to_value(days)?;
        }
        if let Some(l) = change["party"]["events"].as_array() {
            raw["party"]["events"] = json!(l.iter().filter_map(|x| x.as_str()).filter(|x| !x.is_empty()).map(|x| x.chars().take(200).collect::<String>()).take(50).collect::<Vec<_>>());
        }
        if let Some(n) = change["party"]["secs"].as_u64() {
            raw["party"]["secs"] = json!(n.clamp(5, 3600));
        }
        if let Some(l) = change["render"]["folders"].as_array() {
            raw["render"]["folders"] = json!(l.iter().filter_map(|x| x.as_str()).filter(|x| !x.is_empty() && x.len() < 500).take(8).collect::<Vec<_>>());
        }
        if let Some(c) = change.get("calls") {
            if let Some(b) = c["light"].as_bool() {
                if !raw["calls"].is_object() {
                    raw["calls"] = json!({});
                }
                raw["calls"]["light"] = json!(b);
            }
        }
        if let Some(b) = change["desktop"]["on"].as_bool() {
            if b && !crate::desk::SUPPORTED {
                bail!("the Windows Companion works on Windows only");
            }
            if !raw["desktop"].is_object() {
                raw["desktop"] = json!({});
            }
            raw["desktop"]["on"] = json!(b);
        }
        if let Some(d) = change.get("desktop") {
            if !raw["desktop"].is_object() {
                raw["desktop"] = json!({});
            }
            own_pages(&mut raw, "desktop", None, d, layout_json(&self.cfg()))?;
            if let Some(b) = d["dark_stickies"].as_bool() {
                raw["desktop"]["dark_stickies"] = json!(b);
            }
        }
        if let Some(u) = change.get("usage") {
            if !raw["usage"].is_object() {
                raw["usage"] = json!({});
            }
            if let Some(b) = u["live"].as_bool() {
                raw["usage"]["live"] = json!(b);
            }
            if let Some(m) = u["every_min"].as_u64() {
                raw["usage"]["every_min"] = json!(m.clamp(2, 240));
            }
            if let Some(n) = u["gemini_daily"].as_u64() {
                raw["usage"]["gemini_daily"] = json!(n.min(10_000_000));
            }
            if let Some(pl) = u["plans"].as_object() {
                if !raw["usage"]["plans"].is_object() {
                    raw["usage"]["plans"] = json!({});
                }
                for (k, v) in pl {
                    let v = v.as_str().unwrap_or("auto").trim();
                    if !crate::usage::PLATFORMS.contains(&k.as_str()) || v.chars().count() > 24 {
                        bail!("that plan name is too long");
                    }
                    raw["usage"]["plans"][k] = json!(v);
                }
            }
        }
        if let Some(v) = change.get("view") {
            if !raw["view"].is_object() {
                raw["view"] = json!({});
            }
            if let Some(m) = v["mode"].as_str().filter(|m| ["basic", "advanced"].contains(m)) {
                raw["view"]["mode"] = json!(m);
            }
            for (key, known) in [("extras", VIEW_EXTRAS), ("warned", VIEW_WARNINGS)] {
                if let Some(l) = v[key].as_array() {
                    raw["view"][key] = json!(known.iter().filter(|k| l.iter().any(|x| x == **k)).collect::<Vec<_>>());
                }
            }
        }
        if let Some(a) = change.get("app") {
            if !raw["app"].is_object() {
                raw["app"] = json!({});
            }
            if let Some(p) = a["serial_port"].as_str() {
                let ok = p.is_empty() || (p.len() <= 64 && p.chars().all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c)));
                if !ok {
                    bail!("that doesn't look like a serial port name");
                }
                raw["app"]["serial_port"] = json!(p);
            }
            if let Some(d) = a["setup_done"].as_bool() {
                raw["app"]["setup_done"] = json!(d);
            }
            if let Some(f) = a["setup_for"].as_str().filter(|f| ["", "bot", "pc", "both"].contains(f)) {
                raw["app"]["setup_for"] = json!(f);
            }
            if let Some(d) = a["check_updates"].as_bool() {
                raw["app"]["check_updates"] = json!(d);
            }
        }
        // the whole file must still be a valid config
        self.write_raw(raw)?;
        drop(saving);
        let cfg = self.cfg();
        if let Some(v) = change.get("voice") {
            if v.get("output").is_some() || v.get("mix").is_some() {
                self.send_device_json(crate::route_msg(&cfg));
            }
            // (the wake word)
            crate::sounds::tell_all();
        }
        if change.get("desktop").is_some() {
            crate::desk::poke();
        }
        if change.get("ai").is_some() || change.get("usage").is_some() {
            // the bot's Usage page shows the model and effort too
            crate::usage_changed();
        }
        if cfg.ai.platform != old_platform {
            info!("AI switched to {}", crate::ai::display_name(&cfg.ai.platform));
            crate::ai_changed();
            crate::bots::usual_changed(&old_platform, &cfg.ai.platform);
            for id in crate::bots::ids() {
                self.send_to(&id, json!({"t": "ai", "name": crate::ai::display_name(&crate::bots::cfg_for(&id, cfg.clone()).ai.platform)}));
            }
            crate::companions::names_and_ais();
        }
        if ["ai", "ask", "voice", "pictures"].iter().any(|k| change.get(*k).is_some()) {
            crate::askall::tell_desk();
        }
        if ["pages", "layout", "bot_pages"].iter().any(|k| !change[*k].is_null()) {
            crate::bots::pages_moved(&was, &cfg);
            self.send_all_pages();
        } else if !change["keyboard"].is_null() {
            for id in crate::bots::ids() {
                self.send_pages(&id);
            }
        }
        if ["pages", "layout"].iter().any(|k| change.get(*k).is_some()) || ["pages", "layout", "own_pages"].iter().any(|k| !change["desktop"][*k].is_null()) {
            for m in page_messages(&cfg.for_desk()) {
                self.send_desk(m);
            }
        }
        if !change["links"].is_null() {
            crate::links::changed();
        }
        if !change["idle"].is_null() {
            self.tell_idle();
        }
        if !change["taps"].is_null() {
            self.send_boards(&crate::taps::message(&cfg.taps));
        }
        if !change["party"]["upgrade"].is_null() || !change["party"]["upgrade_sound"].is_null() {
            self.send_device_json(json!({"t": "upgrade", "upgrade": cfg.party.upgrade_style(), "upgrade_sound": cfg.party.upgrade_sound}));
        }
        if !change["desktop"]["dark_stickies"].is_null() {
            crate::notes::to_desk(false);
        }
        info!("app: config saved");
        self.event(json!({"k": "state"}));
        Ok(())
    }
}
