#!/bin/bash
# Una actualización de verdad, sin publicar nada: pone esta versión, le ofrece otra desde este mismo ordenador y
# comprueba que se cambia. Para GitHub Actions: abre ventanas, manda teclas e instala y quita cosas del sistema.
set -euo pipefail
cd "$(dirname "$0")/.."
sistema=$(uname -s)
case $sistema in Darwin) sistema=mac ;; Linux) sistema=linux ;; *) sistema=windows ;; esac
raiz=$(mktemp -d)
raiz=$(cd "$raiz" && pwd -P)
web=$raiz/web
exe=; [ $sistema = windows ] && exe=.exe
mkdir -p "$raiz"/{vieja,nueva,app} "$web/latest/download" "$web/download/v99.0.0"
servidor=
trap '[ -z "$servidor" ] || kill "$servidor" 2>/dev/null || true' EXIT

# Sin optimizar del todo y con los datos para depurar pasaría del tope de las descargas.
compila() {
  cargo build -p sobremesa
  cp target/debug/sobremesa$exe "$1/sobremesa$exe"
  if [ $sistema != windows ]; then strip "$1/sobremesa"; fi
}
compila "$raiz/vieja"
[ $sistema = linux ] && sh herramientas/empaquetar-deb.sh "$raiz/vieja/sobremesa" "$raiz/vieja.deb"
[ $sistema = mac ] && sh herramientas/empaquetar-mac.sh "$raiz/vieja/sobremesa" "$raiz/vieja/Sobremesa.app"
cp Cargo.toml Cargo.lock "$raiz/"
perl -0pi -e 's/^version = "[^"]+"/version = "99.0.0"/m' Cargo.toml
compila "$raiz/nueva"
case $(uname -m) in x86_64) tipo=x64 ;; *) tipo=arm64 ;; esac
[ "${PROCESSOR_ARCHITEW6432:-${PROCESSOR_ARCHITECTURE:-}}" = ARM64 ] && tipo=arm64
case $sistema in
  mac)
    sh herramientas/empaquetar-mac.sh "$raiz/nueva/sobremesa" "$raiz/nueva/Sobremesa.app"
    ditto -ck --keepParent "$raiz/nueva/Sobremesa.app" "$web/download/v99.0.0/sobremesa-macos.zip" ;;
  linux)
    cp "$raiz/nueva/sobremesa" "$web/download/v99.0.0/sobremesa-linux-$tipo"
    sh herramientas/empaquetar-deb.sh "$raiz/nueva/sobremesa" "$web/download/v99.0.0/sobremesa-linux-$tipo.deb" ;;
  windows) cp "$raiz/nueva/sobremesa.exe" "$web/download/v99.0.0/sobremesa-windows-$tipo.exe" ;;
esac
cp "$raiz/Cargo.toml" "$raiz/Cargo.lock" .
suma() { if command -v sha256sum > /dev/null; then sha256sum -t "$@"; else shasum -a 256 "$@"; fi; }
(cd "$web/download/v99.0.0"; echo "version = 99.0.0"; suma * | sed 's/^\([0-9a-f]*\) [ *]\(.*\)$/\2 = \1/') > "$web/latest/download/version.txt"
cat "$web/latest/download/version.txt"
python=python3; command -v python3 > /dev/null || python=python
(cd "$web" && exec $python -m http.server 8765 --bind 127.0.0.1 2> "$raiz/pedidos") & servidor=$!
sleep 2
export SOBREMESA_ORIGEN=http://127.0.0.1:8765

version() { "$1" --version 2>/dev/null | tr -d '\r'; }
abiertas() { if [ $sistema = windows ]; then tasklist //FI "IMAGENAME eq sobremesa.exe" //NH | grep -ci sobremesa.exe || true; else pgrep -x sobremesa | wc -l | tr -d ' '; fi; }
falla() { echo "MAL: $1"; cat "$raiz/pedidos"; ls -la "$raiz/app"; retrata; exit 1; }
hasta() { local que=$1; shift; for _ in $(seq 80); do if "$@"; then return; fi; sleep 0.5; done; falla "$que"; }
retrata() {
  case $sistema in
    mac) screencapture -x "${FOTO:-$raiz/foto.png}" ;;
    linux) import -window root "${FOTO:-$raiz/foto.png}" ;;
    windows) powershell -NoProfile -File herramientas/foto.ps1 "$(cygpath -w "${FOTO:-$raiz/foto.png}")" ;;
  esac || true
}
descargada() { grep -q "GET /download/v99.0.0/.* 200" "$raiz/pedidos"; }
ninguna() { [ "$(abiertas)" = 0 ]; }
una() { [ "$(abiertas)" = 1 ]; }
es_nueva() { [ "$(version "$programa")" = "Sobremesa 99.0.0" ]; }
# Cerrar como lo haría una persona, para que guarde y se cambie.
cierra() {
  case $sistema in
    mac) osascript -e 'tell application id "net.sifg.sobremesa" to quit' ;;
    # Con el botón de la barra del propio juego.
    linux) (eval "$(xdotool search --onlyvisible --class sobremesa getwindowgeometry --shell)"
      xdotool mousemove $((X + WIDTH - 23)) $((Y + 20)); sleep 0.3; xdotool click 1) ;;
    windows) taskkill //IM sobremesa.exe ;;
  esac
}
teclas() {
  case $sistema in
    linux) for t in "$@"; do xdotool key "$t"; sleep 0.3; done ;;
    windows) powershell -NoProfile -File herramientas/teclas.ps1 "$@" ;;
  esac
}
pon_la_vieja() {
  if [ $sistema = mac ]; then rm -rf "$raiz/app/Sobremesa.app"; ditto "$raiz/vieja/Sobremesa.app" "$raiz/app/Sobremesa.app"
  else cp "$raiz/vieja/sobremesa$exe" "$programa"; fi
  : > "$raiz/pedidos"
}
if [ $sistema = mac ]; then programa=$raiz/app/Sobremesa.app/Contents/MacOS/sobremesa; else programa=$raiz/app/sobremesa$exe; fi

echo "== Se cambia al cerrarla"
pon_la_vieja
es_nueva && falla "la vieja ya es la nueva"
if [ $sistema = mac ]; then open --env SOBREMESA_ORIGEN="$SOBREMESA_ORIGEN" "$raiz/app/Sobremesa.app"; else "$programa" & fi
hasta "no la descarga" descargada
sleep 6
una || falla "tendría que seguir abierta"
es_nueva && falla "se ha cambiado sin cerrar"
retrata
cierra
hasta "no se cierra" ninguna
hasta "no se ha cambiado" es_nueva
"$programa" & sleep 4
una || falla "la nueva no se queda abierta"
cierra
hasta "la nueva no se cierra" ninguna
[ "$(ls -A "$raiz/app" | wc -l)" -eq 1 ] || falla "ha dejado restos"
if [ $sistema = mac ]; then codesign --verify --deep "$raiz/app/Sobremesa.app"; exit 0; fi

echo "== Se cambia y se vuelve a abrir desde el menú Ayuda"
pon_la_vieja
"$programa" &
hasta "no la descarga" descargada
sleep 6
if [ $sistema = linux ]; then teclas F10 Right Right Up Up Return; else teclas '{F10}' '{RIGHT}' '{RIGHT}' '{UP}' '{UP}' '{ENTER}'; fi
hasta "no se ha cambiado" es_nueva
sleep 4
una || falla "no se ha vuelto a abrir"
retrata
cierra
hasta "no se cierra" ninguna

[ $sistema = linux ] || exit 0
echo "== La del paquete: la cambia el sistema"
# Aquí no hay quien escriba la contraseña.
mkdir "$raiz/bin"
printf '#!/bin/sh\necho "$@" >> %s/permiso\nexec sudo "$@"\n' "$raiz" > "$raiz/bin/pkexec"
chmod +x "$raiz/bin/pkexec"
export PATH=$raiz/bin:$PATH
sudo dpkg -i "$raiz/vieja.deb"
programa=/usr/bin/sobremesa
: > "$raiz/pedidos"
"$programa" &
hasta "no la descarga" descargada
sleep 6
test ! -e "$raiz/permiso"
teclas F10 Right Right Up Up Return
hasta "no se ha cambiado" es_nueva
sleep 4
una || falla "no se ha vuelto a abrir"
cat "$raiz/permiso"
cierra
hasta "no se cierra" ninguna
sudo dpkg -r sifg-sobremesa
test ! -e /usr/bin/sobremesa
