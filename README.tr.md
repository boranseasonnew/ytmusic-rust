# Prism

[English](README.md) · [Türkçe](README.tr.md)

Prism, Windows’ta yerel ses dosyalarını ve YouTube Music kataloğunu aynı pencerede kullanabileceğin bir masaüstü oynatıcı. **2.0.0-alpha.4 bir ön sürümdür.** Kararlı sürüm için [ytmusic-rust 1.1.0](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v1.1.0) sayfasına git.

[Windows x64 EXE’yi indir](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v2.0.0-alpha.4/Prism-2.0.0-alpha.4-Windows-x64.exe) · [Sürüm notları](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v2.0.0-alpha.4) · [SHA-256](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v2.0.0-alpha.4/SHA256SUMS.txt)

## İlk dinleme

1. EXE’yi aç ve **Müziğim** bölümüne bir ses dosyası sürükle. Kurulum gerekmez. Bu ön sürüm dijital olarak imzalanmadı.
2. Alt çubukta ses seviyesinin yanındaki ayar simgesini aç. **Slowed**, **Daycore**, **Nightcore** veya **Sped up** seç. Hızı 0,5× ile 2× arasında, transpozeyi bir oktav aşağı veya yukarı ayarlayabilirsin.
3. **Bu şarkı için hatırla** seçeneği, parçaya döndüğünde o ses ayarlarını geri getirir. Diğer parçalar genel ayarları kullanır. **Normale dön** efektleri sıfırlar.
4. Döngü açıkken simgenin altında kapaktan renk alan bir nokta görünür. Tekrar basınca nokta kaybolur ve çalma sırası devam eder.

![Örnek listelerde ses efektleri, şarkıya özel kayıt ve döngü noktası](docs/prism-sound.png)

*Ekran görüntüsünde yerel test verileri kullanıldı.*

## Arama, listeler ve sözler

- **Ctrl+K** ile ara. Ok tuşlarıyla öneri, şarkı, sanatçı ve albümler arasında gez. **Enter** seçer, **Esc** paneli kapatır. Canlı öneriler açıksa iki karakterden sonra metin YouTube Music’e gider. Tercihi **Ayarlar → Gizlilik** bölümünde değiştirebilirsin.
- Yerel listede **Listeyi düzenle** ile etiket ekle. Listeler ekranında örneğin `#gece` yaz. **Ctrl+F** ile açık listedeki parçaları filtrele. **Ctrl+Z** son yerel silme işlemini sekiz saniye içinde geri alabilir.
- **Mikrofon** veya **Ctrl+L** sözleri açar. LRC, SRT ya da VTT dosyasını pencereye bırak. Bir satıra basarak o ana git, tekerlekle sözleri incele ve **Takibe dön** ile çalmayı izle. **Esc** önceki görünüme döner.
- **Q** sırayı, **Ctrl+M** mini oynatıcıyı, **Ctrl+,** ayarları, **Ctrl+Shift+P** komut aramasını açar. **Alt+← / →** ile gezinebilirsin.

## Hesap ve sınırlar

Windows’ta hesap ve gömülü oynatıcı WebView2 kullanır. Google’ın kendi penceresinden giriş yap. Pencere kendiliğinden kapanmazsa **Prism’e dön** veya **Ctrl+Enter** ile kitaplığı yeniden denetle. Başarısız yenilemede önceki liste ve filtre korunur. Hesap listelerini oluşturma ve düzenleme işlemlerini Music’in kendi düzenleyicisinde tamamlarsın.

Doğrudan ses isteği reddedilirse Music aynı pencerenin içinde açılabilir. Oynatmayı sayfadan başlatmak gerekebilir. Gömülü oynatıcı kendi sesini yönetir. Prism efektleri, söz zamanı ve otomatik sıra takibi burada çalışmaz. Gerçek sorunlu şarkıda 403 sonrası oynatma, kişisel kitaplık ve Discord’da kapak görünümü henüz doğrulanmadı.

Discord paylaşımı her açılışta kapalıdır. Kapak önizlemesi tek başına bir şey göndermez. Genel katalog kapağı için oturum paylaşımını ve kapak bağlantısı iznini aç. Yerel dosyalar, hesap kitaplığından seçilen parçalar ve gömülü oynatma paylaşılmaz.

[Test raporu](native/TESTING.tr.md) · [Gizlilik](docs/PRIVACY.md) · [Aeri karşılaştırması](native/REFERENCE.md) · [Morphe matrisi](native/MORPHE.tr.md)

## Kaynaktan derleme

Windows için Rust, MSVC, Windows SDK, Node.js ve [Tauri gereksinimleri](https://v2.tauri.app/start/prerequisites/) gerekir.

```sh
git clone --branch v2.0.0-alpha.4 https://github.com/boranseasonnew/ytmusic-rust.git
cd ytmusic-rust
npm ci
npm test
cargo test --locked --release --manifest-path native/Cargo.toml --lib
cargo test --locked --release --features custom-protocol
cargo build --locked --release --features custom-protocol
```

Çıktı `target/release/ytmusic-rust.exe` yolundadır. `--mini` mini oynatıcıyı, `--studio` Studio’yu açar. Test amaçlı `visual-test` derlemesini dağıtma.

Prism, **boranseason** tarafından geliştirilen bağımsız bir projedir. Google veya YouTube ile bağlantısı yoktur. [GPL-3.0-only](LICENSE).
