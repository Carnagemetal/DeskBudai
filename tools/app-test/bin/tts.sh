#!/bin/bash
cat >/dev/null; python3 - "$1" <<'P'
import sys,wave,math,struct
w=wave.open(sys.argv[1],'wb');w.setnchannels(1);w.setsampwidth(2);w.setframerate(16000)
w.writeframes(b''.join(struct.pack('<h',int(9000*math.sin(i*.15))) for i in range(24000)));w.close()
P
