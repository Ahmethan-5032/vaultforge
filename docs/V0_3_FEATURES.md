# VaultForge v0.3.0 Feature Notes

Bu sürüm, uygulamayı yalnızca parola saklama aracından daha geniş bir güvenli kasa deneyimine taşımak için hazırlanmıştır.

## UI / UX

- Yağ gibi kayan mikro animasyonlar: menü açılışı, kayıt listesi akışı, şifre önerisi girişi, typing glow, parçacık alanı.
- Hamburger özellik menüsü: gelişmiş araçlar ana ekranı kalabalıklaştırmadan saklanır.
- Kara kutu kasaları: kayıtlar kullanıcı tarafından adlandırılan kutular altında gruplanır.
- Kasa filtresi: tüm kayıtları veya yalnızca seçilen kara kutuyu gösterir.
- Hızlı şablonlar: Login, API, Note, Server kayıt akışları tek tıkla hazırlanır.
- Gizlilik modu: ekrandaki hassas alanları bulanıklaştırır, hover ile geçici görünür.
- Koyu/açık tema ve TR/EN dil desteği korunmuştur.

## Password UX

- Şifre alanına odaklanınca uygulama otomatik güçlü parola önerir.
- Önerilen parolaya tıklanınca parola alana animasyonlu şekilde yazılır.
- Göster/gizle butonu şifre alanının yanında kalır.
- Generator hâlâ manuel kullanılabilir.
- Parola skoru, öneriler ve rotasyon tarihi aynı form içinde gösterilir.

## Security Experience

- Kara kutu adı da kayıt payload'ının şifreli bölümünde tutulur.
- Kayıtlar AES-256-GCM ile şifrelenmiş payload olarak SQLite içinde saklanır.
- Ana parola Argon2id ile doğrulanır.
- Kayıt reveal işlemleri audit log'a düşer.
- Clipboard temizleme ve otomatik gizleme korunmuştur.
- Ana parola değiştirme tüm kayıtları yeniden şifreler.

## Not

Bu sürüm bir öğrenci CV projesi için güçlü, gösterilebilir ve genişletilebilir bir MVP'dir. Gerçek üretim kullanımı için bağımsız kriptografik denetim, kapsamlı test ve imzalı dağıtım gerekir.
