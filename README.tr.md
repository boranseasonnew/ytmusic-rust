# ytmusic-rust

Rust ve Tauri ile geliştirilen bu bağımsız masaüstü istemcisi, YouTube Music’i sistemin web görünümünde açar. Müzik dinlemek için internet bağlantısı gerekir.

[English](README.md) · [Özellikler](docs/FEATURES.md) · [Gizlilik ve güvenlik](docs/PRIVACY.md)

## Hızlı başlangıç

1. [1.0.0 sürüm sayfasından](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v1.0.0) sistemine uygun paketi indir. Apple silicon için aarch64, Intel Mac için x64 seç.
2. Windows’ta `.exe` kurulum dosyasını çalıştır. Linux’ta `.deb` paketini kur veya `.AppImage` dosyasına çalıştırma izni ver. macOS’ta işlemcine uygun `.dmg` dosyasını aç ve uygulamayı Applications klasörüne taşı.
3. Üst çubukta profil ve yayın kontrollerinin yanındaki **Yamalar** simgesine tıkla veya `Ctrl` + `Alt` + `P` tuşlarına bas. `Esc` paneli kapatır. `Ctrl` + `Alt` + `M` mini oynatıcıyı açıp kapatır.

**Güvenlik uyarısı.** Paketlerde dağıtım imzası ve Apple onayı yoktur. İşletim sistemin yayıncı uyarısı gösterebilir veya uygulamayı engelleyebilir. Linux’ta tepsi desteği masaüstü ortamına bağlıdır.

Google, gömülü giriş penceresini reddedebilir. Giriş veya hesap değişiminden sonra Google ekranı takılırsa yalnızca giriş penceresini kapat. Ana pencere yenilenir. **Yamalar → Şarkı sözleri** altında yerel LRC dosyası açabilir veya parça ve sanatçı adını LRCLIB ile paylaşan otomatik aramayı etkinleştirebilirsin.

Kapak veya video üzerinde tekerleği kaydırarak sesi değiştir. Shift ile %1 adımlarla ayarlayabilirsin. Orta tık veya Shift + M sesi kapatıp açar. **Yamalar → Ses düzeyi** bölümünden adımı, yönü, göstergeyi ve oynatıcı çubuğunda kaydırmayı ayarlayabilirsin.

Şarkı ekranında sağdaki **Şarkı Sözleri** sekmesini seç. Senkronize sözler bulunursa etkin satır otomatik ilerler. Bir satıra tıklayarak ilgili saniyeye gidebilirsin. Elle kaydırınca takip 4,5 saniyeliğine durur. Zaman bilgisi yoksa YouTube’un kendi sözleri korunur. Kapak üzerindeki eski kutuyu istersen Yamalar’dan ayrıca açabilirsin.

Karaoke açıkken kelime ve hece zamanları varsa dolgu bu zamanları izler. Yalnızca satır zamanı varsa kelime süreleri tahmin edilir. LRC, SRT ve VTT dosyaları desteklenir. Ekolayzır açıkken çevrim içi parçaların başında ve sonunda sesi kademeli değiştirebilirsin. Sistem tepsisindeki **Yerel dosyalar** penceresi kendi dosyaların arasında çapraz geçiş yapar. YouTube Music’ten ses dosyası indirmez.

Sıra kaydı varsayılan olarak kapalıdır. Açarsan sıradaki parçalar ve isteğe bağlı oynatma konumu YouTube Music’in WebView içindeki yerel depolamasında tutulur. Kaydı kapattığında bu veriler silinir.

Kaynak koddan çalıştırmak için [gerekli araçları](https://v2.tauri.app/start/prerequisites/) kur, ardından proje kökünde `npm ci` ve `npm run tauri -- dev` komutlarını çalıştır.

## Performans ve gizlilik

**Yamalar → Performans** bölümünde animasyonları Windows ayarından bağımsız yönetebilirsin. Performans modu animasyonları ve bulanıklığı kapatır.

YouTube Music, kendi alanındaki yerel tercihleri ve kayıtlı sırayı okuyabilir. **Aynı profilde hesap değiştirirsen yeni hesap önceki sırayı görebilir.** Otomatik söz araması ve SponsorBlock varsayılan olarak kapalıdır. LRCLIB şarkı ve sanatçı adını, SponsorBlock video kimliğinin SHA-256 özetinin ilk dört onaltılık karakterini ve kategori seçimini alır. İki hizmet de IP adresini görebilir. Discord paylaşımını açarsan dinlediğin parçanın adı Discord istemcisine iletilir.

Sıra yedeği parça kimliklerini, başlıkları, sanatçıları ve seçili parçayı içerir. Dosyayı gizli tut. Return YouTube Dislike açıksa video kimliğinin tamamı hizmete gider. Last.fm ve ListenBrainz sistem tepsisinden ayrı ayrı açılır. Parça adı, sanatçı ve tahmini başlangıç zamanı gönderilir. Bu hizmetler IP adresini görebilir, dinleme geçmişin herkese açık olabilir. Ortam değişkenlerindeki anahtarları paylaşma. Paylaşım açıkken müzik sayfasındaki kod hesabın adına kayıt isteyebilir. Hesap değiştirmeden önce paylaşımı kapat. [Kurulum](docs/FEATURES.md) · [Gizlilik](docs/PRIVACY.md)

Giriş penceresini kapatmak oynatmayı keser. Windows’ta gezinme olayları `%LOCALAPPDATA%\app.ytmusicrust.desktop\navigation.log` dosyasına yazılır. Parola, doğrulama kodu veya çerez paylaşma. YouTube Music değişiklikleri yamaları bozabilir ve bazı reklamlar oynayabilir.

Otomatik Edge testinde aynı parça hem yamasız sitede hem yamalı oturumda yaklaşık 60. saniyede beklemeye geçti. Windows WebView2 test kopyasında oynatma 94. saniyeye kadar ilerledi.

**TODO** Gerçek hesapla giriş ve hesap geçişini, Linux ve iki Mac mimarisinde kurulu uygulamanın çalışmasını doğrula.

[Lisans](LICENSE) GPL-3.0-only. Bu projenin YouTube veya Google ile resmî bağlantısı yoktur.
