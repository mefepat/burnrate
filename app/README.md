# Burnrate — Rust + Tauri v2 Masaüstü Uygulaması

Claude Code, Codex, Antigravity, Gemini CLI ve GitHub Copilot için sağlayıcının sunduğu kota dönemlerini izleyen System Tray / Mini Bar uygulaması. Windows x64 paketlerinin yanında Linux paketleme akışı bulunur.

## Gereksinimler

- **Rust (MSVC toolchain):** `rustup` ile `stable-x86_64-pc-windows-msvc`
- **MSVC Build Tools & Windows SDK** (Visual Studio C++ Masaüstü Geliştirme)
- **Node.js** (`@tauri-apps/cli` çalıştırmak için)
- **Microsoft Edge WebView2 Runtime** (Windows 11'de varsayılan; kurulum paketi eksikse otomatik indirir)

## Geliştirme

```powershell
cd app
npm ci
npm run tauri dev
```

## Birim Testleri

```powershell
cd app/src-tauri
cargo test --locked
```

## Release Derleme (`.exe` / `.msi`)

```powershell
cd app
npm run tauri build
```

Üretilen çıktılar:

- Taşınabilir çalıştırılabilir dosya: `app/src-tauri/target/release/burnrate.exe`
- Windows Installer (MSI): `app/src-tauri/target/release/bundle/msi/Burnrate_<sürüm>_x64_en-US.msi`
- Kurulum Sihirbazı (NSIS): `app/src-tauri/target/release/bundle/nsis/Burnrate_<sürüm>_x64-setup.exe`

Depo kökünden `node scripts/check-release.mjs windows` paket sürümlerini kontrol edip `release-artifacts/` altında paketleri ve `SHA256SUMS-windows.txt` dosyasını hazırlar. Linux derlemesinden sonra aynı komutun `linux` seçeneği `.AppImage` ve `.deb` dosyalarını doğrular.

GitHub Actions, Windows ve Linux testlerini push/PR üzerinde çalıştırır. Sürüm etiketinde kilitli bağımlılıklarla paket üretir, Windows NSIS kurulum/açılış/yeniden kurulum/kaldırma kontrolünü çalıştırır ve iki platform başarılı olursa taslak GitHub Release oluşturur. Otomatik kurulum kontrolü yalnızca geçici GitHub Actions runner'ında çalışır; geliştiricinin bilgisayarında çalıştırılmaz. Farklı sürümler arası yükseltme ve MSI yaşam döngüsü için [manuel kontrol listesi](../docs/RELEASE.md) kullanılır.

Windows paketleri henüz Authenticode ile imzalanmaz. SHA-256 özeti yayıncı kimliğini doğrulamaz. Mevcut güncelleme kontrolü yalnızca indirme sayfasını açar; uygulama içinden otomatik kurulum yapmaz.

### Kurulum sihirbazı

Kurulum İngilizce'dir ve kullanıcı klasörüne kurar, yönetici izni istemez. Ayarları `src-tauri/tauri.conf.json` içindeki `bundle.windows.nsis` ve `bundle.windows.wix` bölümlerinde.

- `src-tauri/installer/*.bmp`: Kurulum ekranlarındaki görseller. Değiştirmek için `python src-tauri/installer/make-images.py` çalıştır (Pillow ve Edge ya da Chrome gerekir).
- `src-tauri/installer/hooks.nsh`: Kurulumda eski "Token Tasarruf" sürümünü sessizce kaldırır, ayarlarına dokunmaz. Kaldırırken "uygulama verilerini sil" seçildiyse `~/.burnrate` klasörünü de siler.

Kurulum dosyaları [burnrate.patchtr.com](https://burnrate.patchtr.com) üzerinden dağıtılır.

> **Not:** Veriler `~/.burnrate/` altında tutulur. Eski adla (`~/.token-saver/`) kaydedilmiş ayarlar ilk açılışta oraya kopyalanır.
