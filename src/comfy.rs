//! Pictures made by ComfyUI on this PC, through its own local API: a prompt goes in, a picture comes out. Only this PC is ever
//! talked to (the address must be a loopback one), and nothing but the words and the size is chosen by what was asked: the
//! graph is ours, so an AI can't load a node, a file or an address of its own.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::info;

use crate::ai::{OnText, Piece};
use crate::app::hub;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ComfyCfg {
    #[serde(default)]
    pub on: bool,
    #[serde(default = "d_addr")]
    pub addr: String,
    /// a file name as ComfyUI lists it ("" = the best one found)
    #[serde(default)]
    pub model: String,
    /// "square", "wide" or "tall"
    #[serde(default = "d_shape")]
    pub shape: String,
}
fn d_addr() -> String {
    "127.0.0.1:8188".into()
}
fn d_shape() -> String {
    "square".into()
}
impl Default for ComfyCfg {
    fn default() -> Self {
        Self { on: false, addr: d_addr(), model: String::new(), shape: d_shape() }
    }
}

/// The address, only if it's this PC's own.
pub fn address(t: &str) -> Result<String> {
    let t = t.trim().trim_start_matches("http://").trim_end_matches('/');
    let (host, port) = t.rsplit_once(':').context("the address looks like 127.0.0.1:8188")?;
    let port: u16 = port.parse().context("the address looks like 127.0.0.1:8188")?;
    if !["127.0.0.1", "localhost"].contains(&host) || port == 0 {
        bail!("ComfyUI has to be on this PC: 127.0.0.1 and its port");
    }
    Ok(format!("127.0.0.1:{port}"))
}
fn base() -> Result<String> {
    Ok(format!("http://{}", address(&hub().cfg().comfy.addr)?))
}
/// (never through a proxy, and never off this PC by a redirect)
fn client() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).build().unwrap_or_default()
}
async fn get(path: &str) -> Result<Value> {
    let r = client().get(format!("{}{path}", base()?)).timeout(Duration::from_secs(8)).send().await.map_err(|_| anyhow!(NOT_RUNNING))?.error_for_status()?;
    crate::httpcap::json(r, crate::httpcap::CAP_JSON, "ComfyUI").await
}
const NOT_RUNNING: &str = "ComfyUI isn't running";
const NO_MODEL: &str = "No picture model found";
const NO_MEMORY: &str = "Not enough graphics memory";

/// How a model is run.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Z-Image Turbo, as its own three files
    ZImage,
    Sdxl,
    Flux,
}
#[derive(Clone, Debug)]
pub struct Model {
    pub file: String,
    pub kind: Kind,
}
impl Model {
    pub fn name(&self) -> String {
        match self.kind {
            Kind::ZImage => "Z-Image Turbo".into(),
            _ => self.file.rsplit_once('.').map_or(self.file.clone(), |x| x.0.to_string()),
        }
    }
}
fn listed(v: &Value, node: &str, input: &str) -> Vec<String> {
    v[node]["input"]["required"][input][0].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect()
}
/// The models it can use, best first.
pub async fn models() -> Result<Vec<Model>> {
    let unets = listed(&get("/object_info/UNETLoader").await?, "UNETLoader", "unet_name");
    let ckpts = listed(&get("/object_info/CheckpointLoaderSimple").await?, "CheckpointLoaderSimple", "ckpt_name");
    let mut l: Vec<Model> = unets.into_iter().filter(|f| f.to_ascii_lowercase().contains("z_image_turbo")).map(|file| Model { file, kind: Kind::ZImage }).collect();
    for file in ckpts {
        let low = file.to_ascii_lowercase();
        if low.contains("flux") {
            l.push(Model { file, kind: Kind::Flux });
        } else if low.contains("xl") {
            l.push(Model { file, kind: Kind::Sdxl });
        }
    }
    Ok(l)
}

/// Is it there, and which graphics card does it use?
pub async fn find() -> Result<String> {
    let v = get("/system_stats").await?;
    let card = v["devices"][0]["name"].as_str().unwrap_or("");
    // ("cuda:0 AMD Radeon RX 9070 XT : native")
    let card = card.split(" : ").next().unwrap_or(card);
    Ok(card.split_once(' ').filter(|c| c.0.contains(':')).map_or(card, |c| c.1).to_string())
}

pub fn size(shape: &str) -> (u32, u32) {
    match shape {
        "wide" => (1344, 768),
        "tall" => (768, 1344),
        _ => (1024, 1024),
    }
}

fn graph(m: &Model, prompt: &str, shape: &str, seed: u64) -> Value {
    let (w, h) = size(shape);
    let node = |class: &str, inputs: Value| json!({"class_type": class, "inputs": inputs});
    let sample = |model: Value, pos: Value, neg: Value, latent: Value, steps: u32, cfg: f32, sampler: &str, scheduler: &str| {
        node("KSampler", json!({"model": model, "positive": pos, "negative": neg, "latent_image": latent, "seed": seed, "steps": steps, "cfg": cfg, "sampler_name": sampler, "scheduler": scheduler, "denoise": 1}))
    };
    let save = |from: Value| node("SaveImage", json!({"images": from, "filename_prefix": "deskbudai"}));
    match m.kind {
        Kind::ZImage => json!({
            "1": node("UNETLoader", json!({"unet_name": m.file, "weight_dtype": "default"})),
            "2": node("CLIPLoader", json!({"clip_name": "qwen_3_4b.safetensors", "type": "lumina2"})),
            "3": node("VAELoader", json!({"vae_name": "ae.safetensors"})),
            "4": node("ModelSamplingAuraFlow", json!({"model": ["1", 0], "shift": 3})),
            "5": node("CLIPTextEncode", json!({"clip": ["2", 0], "text": prompt})),
            "6": node("ConditioningZeroOut", json!({"conditioning": ["5", 0]})),
            "7": node("EmptySD3LatentImage", json!({"width": w, "height": h, "batch_size": 1})),
            "8": sample(json!(["4", 0]), json!(["5", 0]), json!(["6", 0]), json!(["7", 0]), 9, 1.0, "res_multistep", "simple"),
            "9": node("VAEDecode", json!({"samples": ["8", 0], "vae": ["3", 0]})),
            "10": save(json!(["9", 0])),
        }),
        _ => {
            let (steps, cfg) = if m.kind == Kind::Flux { (20, 1.0) } else { (25, 7.0) };
            json!({
                "1": node("CheckpointLoaderSimple", json!({"ckpt_name": m.file})),
                "5": node("CLIPTextEncode", json!({"clip": ["1", 1], "text": prompt})),
                "6": node("CLIPTextEncode", json!({"clip": ["1", 1], "text": ""})),
                "7": node("EmptyLatentImage", json!({"width": w, "height": h, "batch_size": 1})),
                "8": sample(json!(["1", 0]), json!(["5", 0]), json!(["6", 0]), json!(["7", 0]), steps, cfg, "euler", if m.kind == Kind::Flux { "simple" } else { "normal" }),
                "9": node("VAEDecode", json!({"samples": ["8", 0], "vae": ["1", 2]})),
                "10": save(json!(["9", 0])),
            })
        }
    }
}

/// Stops our picture if the one who asked has stopped waiting.
struct Stop(Option<String>);
impl Drop for Stop {
    fn drop(&mut self) {
        let Some(id) = self.0.take() else { return };
        let Ok(base) = base() else { return };
        tokio::spawn(async move {
            let c = client();
            let _ = c.post(format!("{base}/queue")).json(&json!({"delete": [id]})).timeout(Duration::from_secs(5)).send().await;
            let _ = c.post(format!("{base}/interrupt")).json(&json!({"prompt_id": id})).timeout(Duration::from_secs(5)).send().await;
        });
    }
}

/// The longest one may take (a big model's first picture loads for a while).
const LONGEST: Duration = Duration::from_secs(600);

pub struct Picture {
    pub bytes: Vec<u8>,
    pub secs: u64,
}

/// Make one. `on` hears how far it's got.
pub async fn make(prompt: &str, shape: &str, on: OnText<'_>) -> Result<Picture> {
    let cfg = hub().cfg().comfy.clone();
    let l = models().await?;
    let m = l.iter().find(|m| m.file == cfg.model).or_else(|| l.first()).context(NO_MODEL)?.clone();
    let mut seed = [0u8; 6];
    let _ = getrandom::fill(&mut seed);
    let seed = seed.iter().fold(0u64, |a, b| a << 8 | u64::from(*b));
    let client_id = format!("deskbudai-{seed:x}");
    // (progress comes over its websocket; without it there's still the picture)
    let mut ws = tokio::time::timeout(Duration::from_secs(5), tokio_tungstenite::connect_async(format!("ws://{}/ws?clientId={client_id}", address(&cfg.addr)?))).await.ok().and_then(|r| r.ok()).map(|x| x.0);
    let prompt: String = prompt.chars().filter(|c| !c.is_control()).take(1000).collect();
    let started = Instant::now();
    let r = client().post(format!("{}/prompt", base()?)).json(&json!({"prompt": graph(&m, &prompt, shape, seed), "client_id": client_id})).timeout(Duration::from_secs(15)).send().await.map_err(|_| anyhow!(NOT_RUNNING))?;
    let ok = r.status().is_success();
    let v: Value = crate::httpcap::json(r, crate::httpcap::CAP_JSON, "ComfyUI").await?;
    let Some(id) = v["prompt_id"].as_str().filter(|_| ok).map(String::from) else {
        info!("comfy: it wouldn't take the picture: {}", v["error"]["message"].as_str().unwrap_or("no reason given"));
        bail!(NO_MODEL);
    };
    let mut stop = Stop(Some(id.clone()));
    let step = |t: String| {
        if let Some(on) = on {
            on(Piece::Step(t));
        }
    };
    step("Making your picture \u{b7} 0%".into());
    let mut shown = 0;
    let done = loop {
        if started.elapsed() > LONGEST {
            bail!("it took too long");
        }
        let wait = tokio::time::sleep(Duration::from_millis(800));
        tokio::pin!(wait);
        loop {
            tokio::select! {
                _ = &mut wait => break,
                m = async { ws.as_mut().unwrap().next().await }, if ws.is_some() => match m {
                    Some(Ok(tokio_tungstenite::tungstenite::Message::Text(t))) => {
                        let v: Value = serde_json::from_str(&t).unwrap_or_default();
                        if v["type"] == "progress" && v["data"]["prompt_id"].as_str().is_none_or(|p| p == id) {
                            let (n, of) = (v["data"]["value"].as_u64().unwrap_or(0), v["data"]["max"].as_u64().unwrap_or(0).max(1));
                            let pc = (n * 100 / of).min(99);
                            if pc >= shown + 10 {
                                shown = pc;
                                step(format!("Making your picture \u{b7} {pc}%"));
                            }
                        }
                    }
                    Some(Ok(_)) => {}
                    _ => ws = None,
                },
            }
        }
        let h = get(&format!("/history/{id}")).await?;
        if !h[&id].is_null() {
            break h[&id].clone();
        }
    };
    stop.0 = None;
    if done["status"]["status_str"] == "error" {
        let why = done["status"]["messages"].to_string().to_ascii_lowercase();
        if why.contains("outofmemory") || why.contains("out of memory") {
            bail!(NO_MEMORY);
        }
        bail!("ComfyUI couldn't make it (its own window says why)");
    }
    let img = &done["outputs"]["10"]["images"][0];
    let r = client().get(format!("{}/view", base()?)).query(&[("filename", img["filename"].as_str().context("no picture came")?), ("subfolder", img["subfolder"].as_str().unwrap_or("")), ("type", img["type"].as_str().unwrap_or("output"))]).timeout(Duration::from_secs(60)).send().await?.error_for_status()?;
    let bytes = crate::httpcap::bytes(r, crate::httpcap::CAP_IMG, "ComfyUI").await?;
    info!("comfy: a picture in {} s", started.elapsed().as_secs());
    Ok(Picture { bytes, secs: started.elapsed().as_secs() })
}

/// Asked for a picture, on the PC or by an AI: ask if it may, make it, save it and show it. What there is to say.
pub async fn picture(prompt: &str, shape: &str, on: OnText<'_>) -> Result<String> {
    crate::bots::check_pc()?;
    let cfg = hub().cfg().comfy.clone();
    if !cfg.on {
        bail!("pictures aren't set up yet: turn on ComfyUI under Integrations");
    }
    let shape = if ["square", "wide", "tall"].contains(&shape) { shape } else { cfg.shape.as_str() };
    let card = format!("\u{201c}{prompt}\u{201d}\n{} \u{b7} on this PC, with ComfyUI.", crate::may::cap(shape));
    let g = crate::may::gate(crate::may::What::Pictures, "Make a Picture", &card).await;
    if g != crate::may::Gate::Yes {
        return Ok(g.said("make it"));
    }
    loop {
        match make(prompt, shape, on).await {
            Ok(p) => return keep(prompt, shape, p),
            Err(e) => {
                let why = e.to_string();
                let (head, text, choices): (&str, &str, &[(&str, &str)]) = match why.as_str() {
                    NOT_RUNNING => ("ComfyUI Isn't Running", "Open it, wait for it to finish loading, then press Try Again.", &[("Open ComfyUI", "open"), ("Try Again", "again"), ("Cancel", "no")]),
                    NO_MEMORY => ("Not Enough Graphics Memory", "Close other apps using the graphics card, or pick a smaller model.", &[("Try Again", "again"), ("Cancel", "no")]),
                    NO_MODEL => ("No Picture Model Found", "ComfyUI has no model DeskBudai can use yet. See Integrations, ComfyUI.", &[("Try Again", "again"), ("Cancel", "no")]),
                    _ => return Err(e),
                };
                match crate::permit::ask_choice(&crate::may::who(), head, text, choices).await.as_deref() {
                    Some("open") => {
                        open_comfy().await;
                        match crate::permit::ask_choice(&crate::may::who(), "Opening ComfyUI", "Wait for it to finish loading, then press Try Again.", &[("Try Again", "again"), ("Cancel", "no")]).await.as_deref() {
                            Some("again") => {}
                            _ => return Ok(format!("{why}, so I haven't made it.")),
                        }
                    }
                    Some("again") => {}
                    _ => return Ok(format!("{why}, so I haven't made it.")),
                }
            }
        }
    }
}
async fn open_comfy() {
    let found = tokio::task::spawn_blocking(crate::apps::list).await.ok().and_then(|l| l.ok()).and_then(|l| l.into_iter().find(|a| a.name.to_ascii_lowercase().contains("comfy")));
    if let Some(a) = found {
        let r = tokio::task::spawn_blocking(move || crate::apps::open(&a.target, &a.exe)).await;
        if !matches!(r, Ok(Ok(_))) {
            tracing::warn!("comfy: couldn't open it");
        }
    }
}

/// Save it in Pictures\DeskBudai (never over one), and show it in the chat.
fn keep(prompt: &str, shape: &str, p: Picture) -> Result<String> {
    let dir = crate::may::folder("Pictures")?.join("DeskBudai");
    std::fs::create_dir_all(&dir)?;
    let png = p.bytes.starts_with(&[0x89, b'P', b'N', b'G']);
    let name = format!("picture {}.{}", chrono::Local::now().format("%Y-%m-%d %H.%M.%S"), if png { "png" } else { "jpg" });
    let path = crate::may::free_name(&dir, &name);
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&path)?;
    std::io::Write::write_all(&mut f, &p.bytes)?;
    // (the Companion gets a smaller copy to show)
    let small = image::load_from_memory(&p.bytes).ok().and_then(|i| {
        let mut out = std::io::Cursor::new(vec![]);
        i.thumbnail(640, 640).to_rgb8().write_to(&mut out, image::ImageFormat::Jpeg).ok()?;
        Some(out.into_inner())
    });
    crate::may::show("picture", &path, small.as_deref(), Some((prompt.to_string(), shape.to_string())));
    if let Some(a) = crate::bots::asker().filter(|a| !crate::companions::is(a)) {
        hub().send_to(&a, json!({"t": "toast", "text": "Picture ready: it's in your chat"}));
    }
    Ok(format!("Here it is. Saved in Pictures\\DeskBudai ({} s).", p.secs))
}

/// For the app page.
pub fn state(cfg: &crate::Config) -> Value {
    json!({"on": cfg.comfy.on, "addr": cfg.comfy.addr, "model": cfg.comfy.model, "shape": cfg.comfy.shape})
}
/// Find ComfyUI and list its models, for the app page.
pub async fn check() -> Value {
    match async { Ok::<_, anyhow::Error>((find().await?, models().await?)) }.await {
        Ok((card, l)) => json!({"ok": true, "card": card, "models": l.iter().map(|m| json!([m.file, m.name()])).collect::<Vec<_>>()}),
        Err(e) => json!({"ok": false, "error": e.to_string()}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_this_pc() {
        assert_eq!(address("http://localhost:8188/").unwrap(), "127.0.0.1:8188");
        for bad in ["192.168.1.2:8188", "example.com:80", "127.0.0.1", "127.0.0.1:0", "127.0.0.1@evil:8188"] {
            assert!(address(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn z_image_is_run_as_the_script_that_works_does() {
        let g = graph(&Model { file: "z_image_turbo_bf16.safetensors".into(), kind: Kind::ZImage }, "a fox", "wide", 5);
        assert_eq!((g["7"]["inputs"]["width"].as_u64(), g["8"]["inputs"]["steps"].as_u64(), g["2"]["inputs"]["type"].as_str()), (Some(1344), Some(9), Some("lumina2")));
    }
}
