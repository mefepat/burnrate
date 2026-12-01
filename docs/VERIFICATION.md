# İmza öncesi hazırlık doğrulaması — 2026-12-01

Bu kayıt yerel kaynak ve Windows derlemesi içindir; canlı site veya yayımlanmış GitHub sürümünün doğrulandığı anlamına gelmez.

| Kontrol | Sonuç |
| --- | --- |
| `cargo test --locked` | 43 başarılı, 0 başarısız, ağ/gerçek oturum gerektiren 3 mevcut test ignored |
| `node --test scripts/tone.test.mjs` | 2 başarılı |
| `node scripts/check-release.mjs` | Sürüm, npm kilidi, 8 JS dosyası ve TR/EN/DE anahtarları başarılı |
| Yanlış sürüm etiketi | `v99.0.0` reddedildi |
| Windows release derlemesi | NSIS EXE ve MSI üretildi |
| `node scripts/check-release.mjs windows` | İki güncel sürüm paketi seçildi ve SHA-256 dosyası üretildi |
| SHA-256 | PowerShell `Get-FileHash` ile paket özetleri ayrıca karşılaştırıldı |
| PowerShell / YAML | Kurulum kontrolü betiğinin sözdizimi ve iki workflow'un YAML ayrıştırması başarılı; bu, GitHub üzerinde işlerin çalıştığına dair kanıt değildir |
| Tarayıcıda örnek verilerle arayüz | Verim ekranında üç dil, dolu/boş tahmin, eski veri etiketi, ana dönem beklenirken haftalık limit uyarısı doğrulandı; JS çalışma hatası görülmedi |
| Arayüz genişlikleri | 720 ve 1180 px'de üç dilde sayfa yatay taşması görülmedi |

Yeni Rust regresyonları önce başarısız olarak gözlendi, düzeltmelerden sonra geçti: süresi dolmuş pencerenin sıfır varsayılmaması, başarısız istekte eski verinin güncel sayılmaması, eski veri uyarılarının bastırılması, eksik/eski haftalık veriden parasal tahmin üretilmemesi ve bilinmeyen kotaların dengede ilan edilmemesi. Kota önbelleğinin 401/bağlantı hatası/429 sonrasında korunması, bekleme süresine uyulması ve başarılı istekle hata durumunun temizlenmesi de dosya tabanlı testle doğrulandı.

## Henüz çalıştırılmayan kontroller

- GitHub Actions Windows/Linux işleri ve geçici runner üzerindeki NSIS yaşam döngüsü betiği.
- Temiz Windows 10/11 üzerinde etkileşimli kurulum, MSI kaldırma ve eski yayımlanmış sürümden yükseltme.
- Linux paketlerinin üretilmesi ve masaüstü üzerinde çalıştırılması.
- Gerçek hesaplarla sağlayıcı erişimi ve gerçek Windows bildirim/başlangıç davranışı.
- Authenticode imzası ve imzalı otomatik güncelleme; bu hazırlığın sonraki aşamasıdır.

Yayın kararı için [RELEASE.md](RELEASE.md) listesini tamamla. Daha önce kaydedilmiş haftalık tahminler geriye dönük yeniden hesaplanmadı; yeni hesaplama ilkesi yeni özetlere uygulanır.
