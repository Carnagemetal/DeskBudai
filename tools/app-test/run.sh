#!/bin/bash
# Runs the bridge on Linux against stand-in services, then a page test: tools/app-test/run.sh calendar_tab.py
# App on 127.0.0.1:8798, bot's WebSocket on 8797, token test-token-123, stand-ins on 9911. Needs: cargo, playwright.
# It makes a build of its own, in target/app-test: only that one listens to the DESKBOT_ switches below (src/switches.rs).
D=$(cd "$(dirname "$0")" && pwd); R=$(cd "$D/../.." && pwd); T=$(readlink -f "$1" 2>/dev/null); [ -f "$T" ] || T="$D/$1"
(cd $R && cargo build -q --release --locked --features test-switches --target-dir target/app-test) || exit 1
# (the bridge has a keeper that starts it again, so both are stopped, before and after)
stop() { for p in $(pgrep -f "deskbot-bridge.*--config deskbot_config.json"); do case "$(readlink /proc/$p/cwd)" in /tmp/e2e*) kill $p;; esac; done; sleep .5; }
stop; stop; E=/tmp/e2e; S=/tmp/stand; rm -rf $E $S; mkdir -p $E/bin $S; cp $D/bin/claude $E/bin/; cp $D/bin/{stt,stt2,tts}.sh $E/; cp $D/bin/ts.sh /tmp/ts.sh; C="${T%.py}.json"; [ -f "$C" ] || C=$D/config.json; cp "$C" $E/deskbot_config.json
chmod +x $E/bin/* $E/*.sh /tmp/ts.sh; cp $D/stand.py $S/; openssl req -x509 -newkey rsa:2048 -nodes -keyout $S/k.pem -out $S/c.pem -days 2 -subj /CN=localhost 2>/dev/null; echo 5 > $S/idle
# stand-ins for the PC's apps, a Steam game and its open window
echo '{"Name":"Spotify","AppID":"C:\\A\\Spotify.exe"}' > $S/apps.json
mkdir -p $S/steam/steamapps; printf '"AppState"\n{\n\t"appid"\t\t"620"\n\t"name"\t\t"Portal 2"\n\t"installdir"\t\t"Portal 2"\n}\n' > $S/steam/steamapps/appmanifest_620.acf
echo "$S/steam/steamapps/common/Portal 2/portal2.exe|PORTAL 2" > $S/windows
(cd $S && exec python3 stand.py > stand.log 2>&1) & P=$!
H=$(date -u +%-H); O=$((H-9)); [ $O -gt 12 ] && O=$((O-24)); Z=$([ $O -ge 0 ] && echo "Etc/GMT+$O" || echo "Etc/GMT$O") # it's always nine in the morning there
mkdir -p "$S/local/Claude-Data/Claude_abc" $S/roaming/Claude
cd $E; env -i TZ=$Z HOME=$E LOCALAPPDATA=$S/local APPDATA=$S/roaming PATH=$E/bin:/usr/bin:/bin DESKBOT_DRYRUN=1 ${DESKBOT_LOGIN:+DESKBOT_LOGIN=1} DESKBOT_TEST_FG=$S/fg DESKBOT_TEST_MIC=$S/mic DESKBOT_TEST_INTERNET=$S/internet DESKBOT_TEST_APPS=$S/apps.json DESKBOT_TEST_STEAM=$S/steam DESKBOT_TEST_WINDOWS=$S/windows DESKBOT_TEST_FOLDER=$S/out DESKBOT_JOB_PATIENCE=12 DESKBOT_IDLE_FILE=$S/idle DESKBOT_MEDIA_FILE=$S/media DESKBOT_TEST_NFC=$S/nfc DESKBOT_TEST_FIREWALL=$E/firewall DESKBOT_OLLAMA_BASE=http://127.0.0.1:9921 "DESKBOT_TEST_CARD=AMD Radeon RX 9070 XT|16" DESKBOT_PARAKEET_URL=http://127.0.0.1:9920 DESKBOT_VLC=http://127.0.0.1:9912 DESKBOT_GEMINI_BASE=http://127.0.0.1:9914/gem DESKBOT_OPENAI_BASE=http://127.0.0.1:9914/oa DESKBOT_GITHUB_API=http://127.0.0.1:9914/gh DESKBOT_TEST_DAY=http://127.0.0.1:9911 DESKBOT_TEST_NEAR=127.0.0.1:8787 DESKBOT_TAILSCALE=/tmp/ts.sh $R/target/app-test/release/deskbot-bridge --config deskbot_config.json > bridge.log 2>&1 & B=$!
sleep 2; TZ=$Z timeout 260 python3 "$T"; kill $B $P 2>/dev/null; stop; stop; grep -aE "WARN|ERROR|panick" $E/bridge.log | tail -20
