# Prism ve ytmusic-rust

[English](README.md) · [Türkçe](README.tr.md)

| Sürüm | Platform | İndir |
| --- | --- | --- |
| **ytmusic-rust 1.1.0** · Kararlı | Windows, Linux, macOS | [Kararlı paketler](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v1.1.0) |
| **Prism 2.0.0-alpha.4** · Ön sürüm | Windows x64 | [Taşınabilir EXE](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v2.0.0-alpha.4/Prism-2.0.0-alpha.4-Windows-x64.exe) · [SHA-256](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v2.0.0-alpha.4/SHA256SUMS.txt) |

## Prism 2.0 ön sürümü

Yerel dosyalarını ve YouTube Music kataloğunu aynı pencerede kullan. **Ctrl+K** ile ara, mikrofonla senkron sözleri aç. Hız, transpoze, bas ve yankı ayarlarını şarkıya özel kaydet. Döngü durumunu simgenin altındaki kapak renkli noktadan takip et.

Bu imzasız ön sürümde hesap ve gömülü oynatıcı için WebView2 gerekiyor. Gerçek şarkılarda 403 sonrası oynatma, kişisel kitaplık ve Discord’da kapak görünümü doğrulanmadı. Gömülü Music oynatıcısında Prism efektleri kullanılamaz.

[Sürüm notları](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v2.0.0-alpha.4) · [Kullanım ve derleme](https://github.com/boranseasonnew/ytmusic-rust/blob/v2.0.0-alpha.4/README.tr.md) · [Test raporu](https://github.com/boranseasonnew/ytmusic-rust/blob/v2.0.0-alpha.4/native/TESTING.tr.md)

![Prism ses paneli ve örnek listeler](https://raw.githubusercontent.com/boranseasonnew/ytmusic-rust/v2.0.0-alpha.4/docs/prism-sound.png)

## ytmusic-rust 1.1.0

Aşağıdaki indirme bağlantıları, özellikler ve derleme adımları bu dalın kararlı sürümüne aittir.

![Örnek verilerle yüzen oynatıcı önizlemesini ve görünüm ayarlarını gösteren Yamalar paneli](docs/patches.png)

## İndir

[İngilizce rehber](README.md) · [Sürüm notları](https://github.com/boranseasonnew/ytmusic-rust/releases/tag/v1.1.0) · [SHA-256 sağlama toplamları](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/SHA256SUMS.txt)

| Platform | 1.1.0 sürümünü indir | Kurulum |
| --- | --- | --- |
| Windows x64 | [Kurulum EXE](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_x64-setup.exe) | Kurulum dosyasını çalıştır. |
| Linux x64 | [DEB](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_amd64.deb) veya [AppImage](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_amd64.AppImage) | DEB paketini kur veya AppImage dosyasına çalıştırma izni ver. |
| macOS Apple silicon | [Apple silicon DMG](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_aarch64.dmg) | Uygulamayı Applications klasörüne sürükle. |
| macOS Intel | [Intel DMG](https://github.com/boranseasonnew/ytmusic-rust/releases/download/v1.1.0/ytmusic-rust_1.1.0_x64.dmg) | Uygulamayı Applications klasörüne sürükle. |

**Bu paketlerde dağıtım imzalama sertifikası ve Apple onayı yoktur.** İşletim sistemin yayıncı uyarısı gösterebilir veya uygulamayı engelleyebilir. Müzik dinlemek için internet bağlantısı gerekir. Linux’ta sistem tepsisi desteği masaüstü ortamına göre değişir.

1.0.0 sürümünden mi geçiyorsun? Yukarıdaki uygun paketi bir kez kur. Sonraki sürümler için **Yamalar → Masaüstü → Güncellemeleri kontrol et** yolunu izle. Windows x64’te onay verdiğinde uygulama kurulum dosyasını indirip çalıştırabilir. Linux ve macOS’ta yalnızca sürüm kontrolü yapılır.

## Özellikler

- **Oturumu geri yükleme.** Tekrar modunu, karışık çalma ayarını ve ses düzeyini hatırlar. İstersen çalma sırasını ve kaldığın konumu da geri yükleyebilirsin.
- **Senkronize şarkı sözleri.** LRC, SRT veya WebVTT dosyası yükle ya da LRCLIB aramasını aç. İlgili ana gitmek için bir satıra tıkla. Zamanlama düzeltmelerini her şarkı için ayrı kaydedebilirsin. ≈ işareti zamanlamanın tahmini olduğunu gösterir.
- **Mini oynatıcı.** Tekrar düğmesi ve süre önizlemesi olan kompakt oynatıcı.
- **Ses kontrolleri.** Kapak üzerinde sesi ayarla, bir bölümü döngüye al veya uyumlu web görünümlerinde on bantlı ekolayzırı kullan.
- **Reklam filtreleme.** Desteklenen oynatıcı yanıtlarını ve bilinen reklam sunucularını filtrele. SponsorBlock isteğe bağlıdır. Bazı reklamlar yine de oynatılabilir.
- **Özelleştirilebilir arayüz.** Yamalar bölümünde 21 dilde arama yap ve Discord Rich Presence’ta hangi bilgilerin görüneceğini seç.

[Özellik rehberi](docs/FEATURES.md) · [Bilinen sınırlamalar](docs/FEATURES.md#limitations)

## Kısayollar

Önce uygulama penceresine odaklan. **Yamalar** panelini üst araç çubuğundaki ayar simgesinden de açabilirsin.

| Kısayol | İşlev |
| --- | --- |
| `Ctrl + Alt + P` / `Esc` | Yamalar panelini aç veya kapat / paneli kapat |
| `Ctrl + Alt + M` | Mini oynatıcıyı aç veya kapat |
| `Shift + ←` / `Shift + →` | Geri / ileri sar |
| `Shift + ↑` / `Shift + ↓` | Oynatıcının sesini artır / azalt |
| `Shift + M` | Sesi kapat veya geri aç |
| `Shift + R` / `Shift + S` | Tekrar modunu değiştir / karışık çalmayı aç veya kapat |
| `Shift + A` / `Shift + B` / `Shift + X` | Döngünün başlangıcını / bitişini işaretle / döngüyü temizle |

## Kaynaktan derleme

Rust’ın kararlı sürümünü, npm ile birlikte Node.js 24’ü ve [Tauri için gerekli araçları](https://v2.tauri.app/start/prerequisites/) kur. Windows, macOS ve Ubuntu bağımlılıkları için [platform kurulumuna](docs/FEATURES.md#platform-setup) bak.

```sh
git clone https://github.com/boranseasonnew/ytmusic-rust.git
cd ytmusic-rust
npm ci
npm run tauri -- dev
```

Testleri çalıştırmadan ve paket oluşturmadan önce geliştirme modunda çalışan uygulamayı durdur.

```sh
npm test
cargo test --locked
npm run tauri -- build
```

Yerel kurulum paketleri `target/release/bundle/` dizinine kaydedilir. Proje [GPL-3.0-only](LICENSE) lisansını kullanır.

## Gizlilik

- **Bu cihazda kalanlar.** Tercihler, kayıtlı çalma sıraları ve şarkıya özel söz zamanlamaları, YouTube Music’in okuyabildiği web görünümü depolamasında kalır. Sıra kaydı varsayılan olarak kapalıdır.
- **Paylaşılan bilgiler.** Etkinleştirirsen LRCLIB, SponsorBlock, Return YouTube Dislike, Last.fm, ListenBrainz ve Discord parça bilgilerini veya kimliklerini alır. Dinleme geçmişin herkese açık olabilir. Elle güncelleme kontrolü GitHub’a bağlanır.
- **Hesaplar ve giriş.** **Aynı profili kullanan hesaplar aynı kayıtlı çalma sırasını görebilir.** Discord paylaşım izni de o profildeki tüm hesaplar için geçerlidir. Giriş bilgilerini ve dışa aktardığın sıraları gizli tut. Google uygulama içinden girişi reddedebilir. Entegrasyonları açmadan önce [veri akışlarını, günlükleri ve güvenlik uyarılarını](docs/PRIVACY.md) incele.

## Bağımsızlık beyanı

ytmusic-rust’ın YouTube veya Google ile resmî bağlantısı yoktur. Bu şirketler projeyi onaylamaz ve projeye sponsor olmaz.
