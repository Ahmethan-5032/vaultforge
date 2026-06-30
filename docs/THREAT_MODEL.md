# Threat Model

## Korunmak istenen varlıklar

- Parolalar
- API anahtarları
- Güvenli notlar
- Kart/kurtarma kodu gibi hassas kayıtlar
- Ana paroladan türetilen şifreleme anahtarı

## Kapsam içi tehditler

- SQLite dosyasının çalınması
- Şifreli yedeğin ele geçirilmesi
- Yanlış ana parola denemeleri
- Zayıf veya tekrar kullanılan parolaların kullanıcıyı riske atması
- Clipboard üzerinde kısa süreli gizli veri kalması

## Kapsam dışı / ileri seviye tehditler

- Cihaz tamamen ele geçirilmişken çalışan keylogger
- Yönetici/root yetkili zararlı yazılım
- Canlı bellek dökümü saldırıları
- Donanım tabanlı yan kanal saldırıları
- Tauri/WebView veya işletim sistemi zero-day açıkları

## Tasarım yaklaşımı

Bu proje “mutlak kırılamazlık” iddiası taşımaz. Amaç, çalınmış veritabanı dosyasını güçlü ana parola olmadan pratikte çözülemez hâle getirmek, gizli bilgilerin düz metin saklanmasını engellemek ve kullanıcıyı zayıf parola davranışlarına karşı uyarmaktır.
