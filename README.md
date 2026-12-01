# Burnrate

AI agent'larındaki kotaları tek yerden izleyen, kullanılmayan hakkın sıfırlanmasına yaklaşınca seni uyaran küçük bir masaüstü uygulaması.

Patch ([patchtr.com](https://patchtr.com)) tarafından yapıldı.

## İndir

Kurulum dosyası: **[burnrate.patchtr.com](https://burnrate.patchtr.com)**

Windows 10/11 (x64) için `.exe` kurulum sihirbazı ya da `.msi`. Kurduktan sonra saatin yanındaki tepside durur.

Linux için `.AppImage` ve `.deb` paketleme akışı da bulunur; yayımlanan dosyaları [GitHub Releases](https://github.com/mefepat/burnrate/releases) üzerinden kontrol edebilirsin. macOS paketi henüz yoktur. Windows paketleri henüz Authenticode ile imzalanmıyor; SmartScreen uyarısı görülebilir.

## Ne yapar

- **Araçları kendisi bulur.** Claude Code, Codex, Antigravity, Gemini CLI ve GitHub Copilot için kota okuyucuları vardır. Cursor, Windsurf, Kiro, opencode, Qwen Code, Ollama ve LM Studio da algılanır; bunların kotası henüz okunmaz. Kota alınabilmesi aracın oturumuna ve sağlayıcı yanıtına bağlıdır.
- **Gerçek kotayı okur.** Yüzdeler tahmin değildir. Her aracın kendi servisinden, aracın bilgisayarında zaten kayıtlı olan oturumuyla alınır.
- **Farklı kota dönemlerini gösterir.** Claude/Codex ve Antigravity verileri yanında Gemini CLI günlük, Copilot aylık kota verileri de desteklenir; her araç her kota dönemini sağlamaz.
- **"Hakların yanacak" uyarısı.** 5 saatlik pencere bitmek üzereyken hâlâ az kullandıysan Windows bildirimi gönderir.
- **Mini bar.** Ekranın kenarında duran, her zaman üstte kalan kompakt bir şerit.
- **Sistem tepsisi.** Saatin yanında durur, üzerine gelince özeti gösterir.
- **Ayarlar.** Araçları aç/kapat, uyarı eşikleri, bildirimler, abonelik tutarları (haftalık verim için), açık/koyu/sistem teması, Windows ile başlat.
- **İşler ve verim.** Planladığın işleri uygun kota penceresinde hatırlatır. Güncel haftalık kota verisi bulunan abonelikler için tahmini kullanım payları ve son sekiz haftanın özetleri gösterilir. TR/EN/DE temel arayüz metinleri ve TRY/USD/EUR gösterimi vardır; para birimi değişimi döviz dönüşümü yapmaz.
- **Bağlantı durumu.** Başarısız istekte son bilinen değer korunur. Eski/hatalı okumalar uyarı ve parasal tahmine katılmaz; süresi biten kota penceresi yeni yanıt gelmeden sıfır kabul edilmez.

Parasal tahmin, aylık abonelik tutarının güncel haftalık kota kullanımına oranlanmasıdır; haftalık tutar için aylık bedel 4,33'e bölünür. Ölçülmüş kazanç, tasarruf veya iade değildir. Haftalık veri yoksa kısa pencere veya oturum sayısından haftalık kullanım üretilmez.

## Gizlilik

Kota okumaları Anthropic, OpenAI, Google ve GitHub servisleriyle veya yerel Antigravity süreciyle yapılır. Ayrıca yeni sürüm kontrolü için en fazla altı saatte bir GitHub Releases API'sine istek gönderilir; bu isteğe araç oturum anahtarları eklenmez. Ağ istekleri ilgili servislere IP adresi ve standart istek bilgilerini iletir. Uygulama analitik/izleme içermez ve kendi merkezi sunucusuna kullanım verisi göndermez.

Ayarlar, planlanan işler, kota önbellekleri ve haftalık tahmin geçmişi `~/.burnrate/` altında tutulur. Eski sürümden (Token Tasarruf) geçenlerin ayarları ilk açılışta kopyalanır. Kimlik bilgileri mevcut araç oturumlarından okunur. Ayrıntılar: [gizlilik açıklaması](docs/PRIVACY.md).

## Kurulum (geliştirici)

Gerekenler: Rust (MSVC toolchain), Visual Studio C++ Build Tools, Node.js, WebView2 (Windows 11'de hazır gelir).

```powershell
cd app
npm ci
npm run tauri dev
```

Test:

```powershell
cd app/src-tauri
cargo test --locked
```

Kurulum paketi (`.msi` ve `.exe`):

```powershell
cd app
npm run tauri build
```

Ayrıntılar için [app/README.md](app/README.md).

Kaynak, sürüm ve çeviri kontrolleri depo kökünden `node scripts/check-release.mjs` ile çalıştırılır. Yayın akışı iki platformun kontrolleri tamamlandıktan sonra paketleri SHA-256 özetleriyle **taslak** sürüme ekler; herkese açık yayın ayrıca yapılır. [Yayın kontrol listesi](docs/RELEASE.md).

## Yeni araç eklemek

Araç tanıma `app/src-tauri/src/detect.rs` içindeki `SPECS` listesindedir. Bir aracın kotasını okumak için `app/src-tauri/src/collectors/` altına bir collector ekleyip `detect.rs` içinde `tracked: true` yapman yeterli. Katkılar açık.

## Lisans

[Apache License 2.0](LICENSE). Kodu kullanabilir, değiştirebilir ve dağıtabilirsin. Dağıtırken [NOTICE](NOTICE) dosyasını ve "Originally developed by Patch (patchtr.com)" atfını korumalısın. Patch adı ve çiçek logosu bu atıf dışında kullanılamaz.

Patch Fell yazı tipi SIL Open Font License 1.1 ile lisanslıdır ([app/ui/fonts/OFL.txt](app/ui/fonts/OFL.txt)).
