# Security Checklist

## Uygulananlar

- [x] Ana parola düz metin saklanmıyor
- [x] Argon2id PHC hash kullanılıyor
- [x] Şifreleme anahtarı için ayrı vault salt kullanılıyor
- [x] Kayıt bazlı AES-256-GCM şifreleme uygulanıyor
- [x] Her kayıt için ayrı nonce üretiliyor
- [x] Kasa kilitlenince bellekteki anahtar zeroize ediliyor
- [x] Ana parola değiştirme ve tüm kayıtları yeniden şifreleme akışı var
- [x] Clipboard temizleme var
- [x] Gizli alan otomatik gizleme var
- [x] Denetim günlüğü var
- [x] Şifreli yedek üretimi var
- [x] Zayıf/tekrar kullanılan/süresi geçmiş parola raporu var

## Üretim seviyesi için yapılması gerekenler

- [ ] Rust unit testleri
- [ ] Nonce reuse testleri
- [ ] Bozuk database recovery testi
- [ ] Yanlış parola / brute-force gecikme testi
- [ ] SQLCipher veya tam veritabanı şifreleme opsiyonu
- [ ] OS keychain / TPM / Secure Enclave entegrasyonu
- [ ] Bellek dökümü saldırılarına karşı platform bazlı hardening
- [ ] Şifreli yedekten içe aktarma
- [ ] Have I Been Pwned k-anonymity ile sızıntı kontrolü
- [ ] Bağımsız güvenlik denetimi
