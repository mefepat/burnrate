# Yayın öncesi kontrol listesi

Bu liste tamamlanmadan taslak sürümü herkese açık yayımlama. İmza öncesi paketler imzasızdır; SHA-256 özetleri yalnızca dosya bütünlüğünü kontrol eder.

## Otomatik kontroller

- Kaynak kontrolü: `node scripts/check-release.mjs` — Tauri/Cargo/Cargo.lock sürümleri, npm kilidi, JavaScript sözdizimi ve TR/EN/DE çeviri anahtarları.
- Ön yüz regresyonları: `node --test scripts/tone.test.mjs` — eski verinin canlı kota rengiyle sunulmaması ve doğrulanmamış sıfırlamanın %0 sayılmaması.
- Testler: `cargo test --locked` (`app/src-tauri` içinde). Gerçek kullanıcı oturumlarına/ağa bağlanan üç mevcut test normal test paketinde bilinçli olarak ignored kalır; çevrimdışı regresyon testleri çalışır.
- Derleme: `npm ci`, ardından `npm run tauri build -- --ci --bundles nsis,msi -- --locked` (`app` içinde). Linux runner'ı `appimage,deb` üretir.
- Paket kontrolü: `node scripts/check-release.mjs windows` veya `linux` — her formatta tek, doğru sürümlü, dolu paket ve SHA-256 özeti.
- Geçici Windows runner'ında NSIS kurulum, 10 saniye süreçte kalma, aynı sürümü yeniden kurma, ayar/iş dosyasının korunması ve kaldırma kontrolü. Bu kontrol pencerenin doğru çizildiğini veya gerçek sağlayıcı erişimini kanıtlamaz.

Windows ve Linux işleri tamamlanınca tek yayın işi **taslak** oluşturur. İşlerden biri başarısızsa taslak oluşturulmaz. `workflow_dispatch` mevcut bir `vMAJOR.MINOR.PATCH` etiketi ister; etiket uygulama sürümüyle aynı olmalıdır. Var olan sürüm dosyaları üzerine yazılmaz. Yeni yayın için önce sürümleri ve Cargo.lock içindeki uygulama kaydını güncelle, yeni etiketi kullan.

## Temiz Windows 10/11 üzerinde manuel doğrulama

Her maddeyi gerçek paket dosyası, Windows sürümü ve sonuçla kaydet. Otomatik süreç kontrolü bu maddelerin yerine geçmez.

- [ ] NSIS standart kullanıcı hesabına yönetici izni istemeden kurulur; WebView2 mevcut/eksik durumları doğrulanır.
- [ ] MSI kurulum ve kaldırma, hedeflenen IT dağıtım koşulunda doğrulanır.
- [ ] Ana pencere, tepsi menüsü, mini bar, bildirim ve Windows başlangıcı çalışır.
- [ ] Önceki yayımlanmış sürüm üzerine yükseltme; ayar, iş, not ve geçmiş korunur.
- [ ] Token Tasarruf'tan veri taşıma; eski dosyalar korunur.
- [ ] Normal kaldırma kullanıcı verisini korur; NSIS veri silme seçeneği yalnızca Burnrate verisini siler.
- [ ] Kurulu araç yokken boş durum; her desteklenen araç için giriş yapılmış/yapılmamış durumları doğrulanır.
- [ ] İnternet kesilmesi, 401/oturum bitmesi, 429 ve yeniden bağlantıda son değer/uyarı davranışı doğrulanır.
- [ ] Kota sıfırlanırken yeni veri gelmeden %0 gösterilmez; eski veri uyarı ve parasal tahmine katılmaz.
- [ ] Verim ekranında kullanılan/kullanılmayan payın tahmini olduğu ve para biriminin dönüşüm yapmadığı açıktır; üç dilde metin taşmaları kontrol edilir.
- [ ] İndirilen paket özetleri yayın dosyalarıyla aynıdır; indirme sayfası doğru sürümü sunar.

## İmzalama ekleneceği zaman

Önce ana uygulama EXE'si, ardından kurulum paketleri sağlayıcının desteklediği akışla imzalanmalı ve zaman damgalanmalıdır. İmzalar paketler son biçimini aldıktan sonra doğrulanmalı; SHA-256 özetleri imzalamadan **sonra** üretilmelidir. İmza doğrulaması başarısızsa sürüm oluşturulmamalıdır.

SignPath başvurusu için gerçek ekip üyeleri/rolleri, 2FA ve yayın onay sorumlusu belirlenmeli; kabul ve entegrasyon tamamlanmadan ücretsiz imzalama sağlandığı yazılmamalıdır. Kurallar: [SignPath koşulları](https://signpath.org/terms).

Windows Authenticode imzası ile Tauri updater paket imzası ayrı mekanizmalardır. Uygulama içinden güncelleme kurulumu sonraki aşamadır; şu an yalnızca sürüm kontrolü ve indirme sayfasına yönlendirme vardır.
