# Burnrate gizlilik ve ağ davranışı

Burnrate hesap açtırmaz ve merkezi analitik/izleme sunucusu kullanmaz. Kota okumak için bilgisayarda zaten oturum açılmış araçların yerel kimlik bilgilerini okur. Bu dosyalar hassastır; destek taleplerine veya hata raporlarına eklenmemelidir.

## Ağ bağlantıları

| Amaç | Hedef | Kullanılan bilgi |
| --- | --- | --- |
| Claude kota sorgusu | `api.anthropic.com` | Mevcut Claude oturumu |
| Claude OAuth token yenileme | `platform.claude.com` / `console.anthropic.com` | Süresi dolan oturumun `refreshToken` bilgisi (yalnızca CLI yenilemezse) |
| Codex kota sorgusu | `chatgpt.com` | Mevcut Codex oturumu |
| Gemini CLI proje ve kota sorgusu | `cloudcode-pa.googleapis.com` | Mevcut Gemini CLI oturumu ve proje bilgisi |
| Copilot kota sorgusu | `api.github.com/copilot_internal/user` | Mevcut Copilot oturumu |
| Antigravity kota sorgusu | `127.0.0.1` üzerindeki yerel süreç | Yerel süreç bağlantı bilgileri |
| Yeni sürüm kontrolü | `api.github.com/repos/mefepat/burnrate/releases/latest` | Uygulama adı/sürümü içeren User-Agent; araç oturum anahtarı eklenmez |

Tüm internet bağlantılarında ilgili hizmet IP adresini ve standart istek bilgilerini görebilir. Sağlayıcıların kendi gizlilik kuralları geçerlidir. Sürüm kontrolü, başarısız girişimler dahil, altı saatlik yerel önbellekle sınırlandırılır. Açıkça tıklanan site/GitHub bağlantıları varsayılan tarayıcıda açılır; tarayıcının kendi oturumu ve ayarları geçerlidir. Windows'ta WebView2 eksikse kurulum, Microsoft'tan WebView2 bootstrapper indirir.

Claude oturumu sona ererse uygulama gerektiğinde kurulu Claude CLI üzerinden oturum yenilemeyi deneyebilir; CLI kendi oturum dosyalarını ve sağlayıcı bağlantılarını yönetir. Kota sağlayıcıları kapatılabilir; mevcut sürümde yeni sürüm kontrolü için ayrı kapatma anahtarı yoktur.

## Yerel kayıtlar

`~/.burnrate/` altında ayarlar, abonelik tutarları, planlanan işler ve notları, bildirim geçmişi, kota önbellekleri, sürüm kontrolü önbelleği ve en fazla sekiz haftalık tahmin özeti tutulur. Bu dosyalar uygulama tarafından ayrıca şifrelenmez. İş notlarına parola veya oturum anahtarı yazılmamalıdır.

Çalışma saati özeti için araçların yerel oturum/log dosyalarının zaman bilgileri okunur; konuşmalar merkezi bir sunucuya yüklenmez. Token Tasarruf'tan ilk geçişte eski `.token-saver` klasöründeki veriler yeni klasöre kopyalanır; eski klasör otomatik silinmez.

NSIS kaldırıcı varsayılan olarak kullanıcı verilerini korur. “Uygulama verilerini sil” seçeneği `.burnrate` klasörünü kaldırır. Diğer paketlerde uygulama kapatıldıktan sonra bu klasör elle silinebilir. Araçların kendi oturumları ayrı klasörlerde kalır.
