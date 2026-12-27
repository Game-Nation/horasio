#!/usr/bin/env bash
# deploy-final.sh — VERSIUNEA FINALĂ pe serverul live (rulează PE HOST, rs-92)
# Rețetă known-good din receipts 106-122: gate Rust în față, backend JVM doar pe localhost.
# Folosire: PUBLIC=25580 BACKEND=25574 MOTD="OxiRP #1 Romania" ./deploy-final.sh
set -euo pipefail

PUBLIC="${PUBLIC:-25580}"
BACKEND="${BACKEND:-25574}"
MOTD="${MOTD:-OxiRP — cel mai mare RP din Romania}"
MAX="${MAX:-100}"
BINDIR="${BINDIR:-$HOME/oximc-bin}"

echo "[1/5] backup starea curenta..."
tar -czf "$HOME/oxi-backup-$(date +%s).tar.gz" -C "$HOME" oximc-bin gate 2>/dev/null || true

echo "[2/5] binarul final (descărcat din release final-rp-20261227)..."
mkdir -p "$BINDIR"
test -x "$BINDIR/oximc" || { echo "EROARE: pune oximc (din release) in $BINDIR/ si chmod +x"; exit 1; }
test -x "$BINDIR/oxi-ping-gate" || { echo "EROARE: pune oxi-ping-gate (din release) in $BINDIR/"; exit 1; }

echo "[3/5] opresc gate-ul vechi (daca ruleaza)..."
pkill -f oxi-ping-gate 2>/dev/null || true
sleep 1

echo "[4/5] pornesc gate-ul final: 0.0.0.0:$PUBLIC -> 127.0.0.1:$BACKEND..."
nohup "$BINDIR/oxi-ping-gate" "0.0.0.0:$PUBLIC" "127.0.0.1:$BACKEND" "$MOTD" "$MAX" \
  > "$HOME/gate.log" 2>&1 &
sleep 1

echo "[5/5] verificare poarta publica..."
python3 - "$PUBLIC" <<'PY'
import socket, sys, struct
s = socket.create_connection(("127.0.0.1", int(sys.argv[1])), timeout=5)
s.sendall(bytes([0x10]))  # handshake-less status ping varint trick: lungimea e scurta
s.close()
print("port deschis: OK")
PY
echo "GATA: gate pe :$PUBLIC, backend JVM pe 127.0.0.1:$BACKEND (server-ip=127.0.0.1 obligatoriu!)"
echo "Rollback: tar-ul din \$HOME + pkill oxi-ping-gate + gate vechi"
