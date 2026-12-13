#!/usr/bin/env bash
# Autotest du smoke de la livraison locale (harness/smoke-os.sh), sans grappe : un faux OS local
# (python3, port libre de 127.0.0.1) rend les codes choisis. Témoin (200, 401) → vert ; une commande
# sans jeton acceptée (200), une santé en 503, un OS muet → rouge. Story 4.5b : `/pret` (200 vert,
# 503 rouge) et le flux 4 de harness/flux-os.py (un OS qui accepte tout jeton → rouge). Appelé par harness/autotest.sh ;
# aussi la sélection `script:` du mutant M-DoD-2-5.
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$H/smoke-os.sh"
T="$(mktemp -d)"; PID=""
trap '[ -n "$PID" ] && kill "$PID" 2>/dev/null; rm -rf "$T"' EXIT
echec=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; echec=1; }
cat >"$T/faux_os.py" <<'PY'
import http.server, sys
sante, commande = int(sys.argv[2]), int(sys.argv[3])
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def repondre(self, c):
        self.send_response(c); self.send_header("Content-Length", "0"); self.end_headers()
    def do_GET(self): self.repondre(sante if self.path in ("/sante", "/pret") else 404)
    def do_POST(self):
        self.rfile.read(int(self.headers.get("Content-Length", 0)))
        self.repondre(commande if self.path == "/v1/commandes" else 404)
s = http.server.HTTPServer(("127.0.0.1", 0), H)
open(sys.argv[1], "w").write(str(s.server_port)); s.serve_forever()
PY
faux() {  # faux <santé> <commande> : lance le faux OS, exporte BASE
  [ -n "$PID" ] && kill "$PID" 2>/dev/null; rm -f "$T/port"
  python3 "$T/faux_os.py" "$T/port" "$1" "$2" & PID=$!
  timeout 10 bash -c "until [ -s '$T/port' ]; do sleep 0.2; done" || { ko "faux OS non démarré"; return 1; }
  BASE="http://127.0.0.1:$(cat "$T/port")"
}
cas() {  # cas <libellé> <santé> <commande> <code attendu de smoke_os>
  faux "$2" "$3" || return
  smoke_os "$BASE" >"$T/s" 2>&1; local c=$?
  if [ "$c" -eq "$4" ] || { [ "$4" -ne 0 ] && [ "$c" -ne 0 ]; }; then ok "smoke : $1"; else ko "smoke : $1 (code $c) : $(cat "$T/s")"; fi
}
cas "santé 200, commande sans jeton 401 → vert (témoin)" 200 401 0
cas "commande sans jeton acceptée (200) → rouge" 200 200 1
cas "commande sans jeton en erreur serveur (500) → rouge" 200 500 1
cas "santé 503 → rouge" 503 401 1
# Disponibilité (story 4.5b) : `/pret` 200 → vert ; 503 → rouge (délai court).
cas_pret() {  # <libellé> <code de /pret> <attendu : 0 vert, 1 rouge>
  faux "$2" 401 || return
  pret_os "$BASE" 4 >"$T/s" 2>&1; local c=$?
  if { [ "$3" -eq 0 ] && [ "$c" -eq 0 ]; } || { [ "$3" -ne 0 ] && [ "$c" -ne 0 ]; }; then ok "pret : $1"; else ko "pret : $1 (code $c)"; fi
}
cas_pret "/pret 200 → vert (témoin)" 200 0
cas_pret "/pret 503 → rouge" 503 1
kill "$PID" 2>/dev/null; PID=""
# Flux 4 de harness/flux-os.py contre un faux OS et un faux Keycloak (même serveur) : témoin qui
# refuse comme le contrat → vert ; un OS qui accepte tout jeton → rouge.
cat >"$T/faux_flux.py" <<'PY'
import http.server, json, sys
permissif = sys.argv[2] == "permissif"
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def repondre(self, c, v):
        b = json.dumps(v).encode()
        self.send_response(c); self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        self.rfile.read(int(self.headers.get("Content-Length", 0)))
        if self.path.endswith("/openid-connect/token"):
            return self.repondre(200, {"access_token": "tete.charge.signature", "refresh_token": "r"})
        if permissif:
            return self.repondre(202, {"doublon": False})
        a = self.headers.get("Authorization")
        self.repondre(401, {"code": "jeton_absent" if a is None else "jeton_invalide"})
s = http.server.HTTPServer(("127.0.0.1", 0), H)
open(sys.argv[1], "w").write(str(s.server_port)); s.serve_forever()
PY
cas_flux() {  # <libellé> <témoin|permissif> <attendu : 0 vert, 1 rouge>
  rm -f "$T/port"; python3 "$T/faux_flux.py" "$T/port" "$2" & PID=$!
  timeout 10 bash -c "until [ -s '$T/port' ]; do sleep 0.2; done" || { ko "faux OS de flux non démarré"; return; }
  local b="http://127.0.0.1:$(cat "$T/port")" c
  KZ_OS="$b" KZ_KC="$b" KZ_MDP_1=fictif timeout 60 python3 "$H/flux-os.py" refus >"$T/s" 2>&1; c=$?
  kill "$PID" 2>/dev/null; PID=""
  if { [ "$3" -eq 0 ] && [ "$c" -eq 0 ]; } || { [ "$3" -ne 0 ] && [ "$c" -ne 0 ]; }; then ok "flux : $1"; else ko "flux : $1 (code $c) : $(tail -2 "$T/s")"; fi
}
cas_flux "refus du contrat (401 jeton_absent, jeton_invalide) → vert (témoin)" témoin 0
cas_flux "OS qui accepte tout jeton → rouge" permissif 1
# OS muet : port fermé.
smoke_os "http://127.0.0.1:9" >"$T/s" 2>&1 && ko "smoke : OS muet passe" || ok "smoke : OS muet → rouge"
[ "$echec" -eq 0 ] && echo "livraison (autotest): 🟢 le smoke, /pret et les flux savent rougir." || echo "livraison (autotest): 🔴 le smoke passe à tort."
exit "$echec"
