# VaultForge v0.4.0 — Full UI/UX Redesign

Bu sürümde uygulamanın önceki arayüzü tamamen kaldırıldı ve sıfırdan yeni bir görsel sistem kuruldu.

## Ana hedef

- Daha sakin, premium ve modern bir ürün hissi
- Daha akıcı geçişler ve mikro animasyonlar
- Daha az karmaşa ile daha fazla özellik
- Kasa, güvenlik ve ayarlar akışının üst navigasyon üzerinden daha hızlı erişilmesi
- Şifre üretme, önerme, göster/gizle ve kayıt oluşturma deneyiminin tek panelde toplanması

## Değişen UI sistemi

- Sol ağırlıklı eski layout kaldırıldı.
- Üst komut çubuğu eklendi.
- Kasa, Güvenlik ve Ayarlar görünümü üstteki segment kontrolüne taşındı.
- Yeni aurora/mesh arka plan sistemi eklendi.
- Glassmorphism kart sistemi yeniden yazıldı.
- Kayıt listesi, detay ve kayıt formu üç parçalı workspace haline getirildi.
- Özellikler hamburger popover içine alındı.
- Light/dark tema değişkenleri baştan düzenlendi.

## Animasyonlar

- Aurora arka plan parçacıkları
- Mesh grid hareketi
- Kart giriş animasyonları
- Hover glow efektleri
- Item card sweep animasyonu
- Skor orb pulse animasyonu
- Otomatik parola önerisi popover animasyonu
- Şifre input typewriter cursor animasyonu
- Loader orbital animasyonu

## Kullanıcı deneyimi

- Şifre alanına focus olunca otomatik güçlü parola önerilir.
- Öneriye tıklanınca parola animasyonlu biçimde alana yazılır.
- Şifre alanında göster/gizle butonu korunur.
- Üret butonu doğrudan güçlü parola oluşturur.
- Kasa içindeki kara kutular carousel benzeri kartlarla filtrelenir.
- Gelişmiş araçlar ana ekranı kirletmemek için hamburger menüde tutulur.
- Güvenlik merkezi ayrı kokpit görünümüne taşındı.

## Korunan özellikler

- AES-GCM şifreli kayıt payload sistemi
- Argon2 ana parola doğrulama
- SQLite yerel kasa
- Ana parola değiştirme
- Denetim günlüğü
- Şifreli yedek alma
- Otomatik kilit
- Clipboard temizleme
- Gizli alan otomatik gizleme
- TR/EN dil desteği
- Açık/koyu tema
- Kara kutu/tag tabanlı kasa gruplama
