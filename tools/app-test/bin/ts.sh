#!/bin/bash
S=/tmp/ts.state; [ -f $S ] || echo Running > $S
case "$1" in up) echo Running > $S;; down) echo Stopped > $S;;
status) echo "{\"BackendState\":\"$(cat $S)\",\"Self\":{\"DNSName\":\"study-pc.tail1.ts.net.\",\"TailscaleIPs\":[\"100.64.0.1\"]},\"Peer\":{\"a\":{\"DNSName\":\"home-server.tail1.ts.net.\",\"OS\":\"linux\",\"TailscaleIPs\":[\"100.64.0.3\"],\"Online\":true},\"b\":{\"DNSName\":\"laptop.tail1.ts.net.\",\"OS\":\"windows\",\"TailscaleIPs\":[\"100.64.0.2\"],\"Online\":false}}}";; esac
