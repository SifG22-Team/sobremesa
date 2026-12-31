#!/bin/sh
# Crea la app a partir de lo compilado con «cargo build --release». Se puede decir qué programa y a dónde.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
programa=${1:-target/release/sobremesa}
app=${2:-target/Sobremesa.app}
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$programa" "$app/Contents/MacOS/sobremesa"
cp app/recursos/marca/sobremesa.icns LICENCIAS.md app/recursos/*-OFL.txt "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<FIN
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Sobremesa</string>
  <key>CFBundleIdentifier</key><string>net.sifg.sobremesa</string>
  <key>CFBundleExecutable</key><string>sobremesa</string>
  <key>CFBundleIconFile</key><string>sobremesa</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleDevelopmentRegion</key><string>es</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.card-games</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
FIN
# Firma local, sin cuenta de Apple: en Apple silicon hace falta para que se abra.
codesign --force --deep --sign - "$app"
echo "Lista en $app"
