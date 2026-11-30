# Burnrate — Rust + Tauri v2 Masaüstü Uygulaması

AI agent'ları için 5 saatlik ve haftalık kota takibi, yanma uyarısı ve native System Tray / Mini Bar uygulaması.

## Gereksinimler

- **Rust (MSVC toolchain):** `rustup` ile `stable-x86_64-pc-windows-msvc`
- **MSVC Build Tools & Windows SDK** (Visual Studio C++ Masaüstü Geliştirme)
- **Node.js** (`@tauri-apps/cli` çalıştırmak için)
- **Microsoft Edge WebView2 Runtime** (Windows 11'de varsayılan; kurulum paketi eksikse otomatik indirir)

## Geliştirme

```powershell
cd app
npm install
npm run tauri dev
```

## Birim Testleri

```powershell
cd app/src-tauri
cargo test
```

## Release Derleme (`.exe` / `.msi`)

```powershell
cd app
npm run tauri build
```

Üretilen çıktılar:

- Taşınabilir çalıştırılabilir dosya: `app/src-tauri/target/release/burnrate.exe`
- Windows Installer (MSI): `app/src-tauri/target/release/bundle/msi/Burnrate_0.1.0_x64_en-US.msi`
- Kurulum Sihirbazı (NSIS): `app/src-tauri/target/release/bundle/nsis/Burnrate_0.1.0_x64-setup.exe`

### Kurulum sihirbazı

Kurulum İngilizce'dir ve kullanıcı klasörüne kurar, yönetici izni istemez. Ayarları `src-tauri/tauri.conf.json` içindeki `bundle.windows.nsis` ve `bundle.windows.wix` bölümlerinde.

- `src-tauri/installer/*.bmp`: Kurulum ekranlarındaki görseller. Değiştirmek için `python src-tauri/installer/make-images.py` çalıştır (Pillow ve Edge ya da Chrome gerekir).
- `src-tauri/installer/hooks.nsh`: Kurulumda eski "Token Tasarruf" sürümünü sessizce kaldırır, ayarlarına dokunmaz. Kaldırırken "uygulama verilerini sil" seçildiyse `~/.burnrate` klasörünü de siler.

Kurulum dosyaları [burnrate.patchtr.com](https://burnrate.patchtr.com) üzerinden dağıtılır.

> **Not:** Veriler `~/.burnrate/` altında tutulur. Eski adla (`~/.token-saver/`) kaydedilmiş ayarlar ilk açılışta oraya kopyalanır.
