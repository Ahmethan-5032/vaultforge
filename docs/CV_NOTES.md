# CV ve Mülakat Notları

## Kısa CV cümlesi

Rust, Tauri ve Svelte kullanarak AES-256-GCM kayıt şifrelemeli, Argon2id ana parola doğrulamalı, yerel SQLite üzerinde çalışan çok dilli masaüstü parola yöneticisi geliştirdim.

## Daha güçlü CV maddeleri

- Tauri v2 ve Rust backend ile cross-platform masaüstü güvenli kasa uygulaması geliştirdim.
- SQLite üzerinde hassas kayıtları düz metin yerine `nonce + ciphertext` formatında sakladım.
- Kayıt gövdelerini AES-256-GCM ile şifreledim; ana parola doğrulamasını Argon2id PHC hash formatıyla uyguladım.
- Ana parola değiştirme akışında tüm kayıtları eski anahtarla çözüp yeni anahtarla yeniden şifreleyen re-key mekanizması geliştirdim.
- Svelte + TypeScript ile tema destekli, çok dilli, responsive ve animasyonlu modern masaüstü arayüzü tasarladım.
- Güvenlik skoru, zayıf/tekrar kullanılan parola analizi, parola rotasyon tarihi, denetim günlüğü ve şifreli yedek özellikleri ekledim.

## Mülakatta anlatılabilecek teknik kararlar

### Neden Tauri?

Electron'a göre daha küçük binary, Rust backend, sistem WebView'i ve masaüstü API'lerine daha kontrollü erişim.

### Neden Argon2id?

Ana parolalar hızlı hash algoritmalarıyla saklanmamalı. Argon2id memory-hard olduğu için brute-force maliyetini artırır.

### Neden AES-GCM?

AES-GCM hem gizlilik hem bütünlük sağlar. Yanlış anahtar veya bozulmuş veri çözme aşamasında hata üretir.

### Neden kayıt bazlı şifreleme?

Her kayıt için farklı nonce kullanılır. Kayıt güncellemesi kolaylaşır ve tek kayıt bozulduğunda tüm kasa kullanılamaz hâle gelmez.

### Neden “kırılamaz” demiyorum?

Güvenlikte mutlak iddia doğru değildir. Doğru ifade: güçlü kriptografik tasarım, makul tehdit modeli, denetim, test ve platform hardening ile riskin ciddi biçimde azaltılmasıdır.

## Demo sırasında gösterilecek ekranlar

1. İlk kasa oluşturma
2. Kayıt ekleme ve parola üretici
3. Gizli alanı gösterme/kopyalama ve otomatik gizleme
4. Güvenlik merkezi
5. Ana parola değiştirme ve yeniden şifreleme
6. Açık/koyu tema ve TR/EN dil seçimi
