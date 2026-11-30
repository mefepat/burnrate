# Burnrate

AI agent'larındaki 5 saatlik ve haftalık kotanı tek yerden izleyen, boşa gidecek hakkın olduğunda seni uyaran küçük bir Windows uygulaması.

Patch ([patchtr.com](https://patchtr.com)) tarafından yapıldı.

## İndir

Kurulum dosyası: **[burnrate.patchtr.com](https://burnrate.patchtr.com)**

Windows 10/11 (x64) için `.exe` kurulum sihirbazı ya da `.msi`. Kurduktan sonra saatin yanındaki tepside durur.

## Ne yapar

- **Araçları kendisi bulur.** Açılışta bilgisayarındaki Claude Code, Codex ve Antigravity kurulumlarını tanır, yalnızca kurulu olanları gösterir. Cursor, Windsurf, Gemini CLI, GitHub Copilot, Kiro, Ollama, LM Studio gibi araçları da görür ve listeler. Bunların kotası henüz okunamıyor.
- **Gerçek kotayı okur.** Yüzdeler tahmin değildir. Her aracın kendi servisinden, aracın bilgisayarında zaten kayıtlı olan oturumuyla alınır.
- **"Hakların yanacak" uyarısı.** 5 saatlik pencere bitmek üzereyken hâlâ az kullandıysan Windows bildirimi gönderir.
- **Mini bar.** Ekranın kenarında duran, her zaman üstte kalan 600×52 px'lik bir şerit.
- **Sistem tepsisi.** Saatin yanında durur, üzerine gelince özeti gösterir.
- **Ayarlar.** Araçları aç/kapat, uyarı eşikleri, bildirimler, abonelik tutarları (haftalık verim için), açık/koyu/sistem teması, Windows ile başlat.

## Gizlilik

Uygulama yalnızca kullandığın araçların kendi servislerine bağlanır (Anthropic, OpenAI ve yerel Antigravity süreci). Başka hiçbir sunucuya veri göndermez, analiz/izleme içermez. Ayarlar `~/.burnrate/` altında durur. Eski sürümden (Token Tasarruf) geçenlerin ayarları ilk açılışta otomatik taşınır.

## Kurulum (geliştirici)

Gerekenler: Rust (MSVC toolchain), Visual Studio C++ Build Tools, Node.js, WebView2 (Windows 11'de hazır gelir).

```powershell
cd app
npm install
npm run tauri dev
```

Test:

```powershell
cd app/src-tauri
cargo test
```

Kurulum paketi (`.msi` ve `.exe`):

```powershell
cd app
npm run tauri build
```

Ayrıntılar için [app/README.md](app/README.md).

## Yeni araç eklemek

Araç tanıma `app/src-tauri/src/detect.rs` içindeki `SPECS` listesindedir. Bir aracın kotasını okumak için `app/src-tauri/src/collectors/` altına bir collector ekleyip `detect.rs` içinde `tracked: true` yapman yeterli. Katkılar açık.

## Lisans

[Apache License 2.0](LICENSE). Kodu kullanabilir, değiştirebilir ve dağıtabilirsin. Dağıtırken [NOTICE](NOTICE) dosyasını ve "Originally developed by Patch (patchtr.com)" atfını korumalısın. Patch adı ve çiçek logosu bu atıf dışında kullanılamaz.

Patch Fell yazı tipi SIL Open Font License 1.1 ile lisanslıdır ([app/ui/fonts/OFL.txt](app/ui/fonts/OFL.txt)).
