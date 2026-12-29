# Prism 2.0.0-alpha.4 Windows x64 testleri

Dağıtılan imzasız dosya `Prism-2.0.0-alpha.4-Windows-x64.exe`. İndirdikten sonra PowerShell'de `Get-FileHash .\Prism-2.0.0-alpha.4-Windows-x64.exe -Algorithm SHA256` çıktısını sürümdeki `SHA256SUMS.txt` ile karşılaştır.

## Paket üzerinde yapılan kontroller

Geçici profillerde 10 senaryo geçti. Açılış, pencereye gömülen WebView2, test sinyalini susturma ve açma, yapay bir erişim reddinden sonra yerel oynatıcıdan geçiş, otomatik ve manuel giriş dönüşleri, kitaplık okuma, servis penceresi, herkese açık katalog ve giriş sayfası kontrol edildi. Önceki derlemede manuel dönüş bir kez zaman aşımına uğradı. Düzeltmeden sonra aynı senaryo üç denemede de geçti.

## Ses ve kaynak kodu

- Yerel Rust testlerinde 186 test geçti. Varsayılan koşuda atlanan dokuz testin sekizi geliştirme sırasında ayrıca geçti.
- Windows ses çıkışında yerel bir test kaydının iki kez tekrar ettiği, döngü kapanınca sıranın ilerlediği ve dört ses modunun çalma hızını değiştirdiği ölçüldü. Duraklatma, konum değiştirme, sessize alma ve parçalar arası geçiş de denendi.
- Genel bağlantı üzerinden bir konuşma kaydının sesi çözüldü. Müzik aramasından gerçek şarkı çalma testi çalıştırılmadı.
- Web arayüzü testlerinde denetimli yanıtlar kullanıldı. Hesap dönüşleri ve kitaplık senaryoları kişisel bir hesabın verilerine erişildiğini göstermez.

## Doğrulanmamış davranışlar

Gerçek bir şarkının HTTP 403 sonrasında oynatılması, kişisel kitaplığın eksiksiz yüklenmesi ve Discord'da canlı kapak gösterimi doğrulanmadı. Gömülü oynatıcıda kullanıcının yeniden oynat düğmesine basması gerekebilir. Yerel ses efektleri, sıradaki parçaya otomatik geçiş ve zamanlı sözler bu oynatıcıyı kontrol etmez.
