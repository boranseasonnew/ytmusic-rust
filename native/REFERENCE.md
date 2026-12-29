# Prism 2.0.0-alpha.4 ve Aeri v0.5.1

Karşılaştırma Aeri’nin [v0.5.1 kaynak ağacına](https://github.com/grapedjuice/aeri/tree/v0.5.1) ve Prism’in Windows derlemesine dayanıyor. İki uygulamada aynı hesapla eşzamanlı bir canlı deneme yapılmadı.

| Alan | Prism’de kullanım | Ayrım ve sınır |
| --- | --- | --- |
| Ses | Alt çubuktaki ayar simgesinden dört mod, hız, perdeyi koruma, ±12 yarım ses, bas ve üç yankı alanı. | [Aeri’deki hazır ayarlar](https://github.com/grapedjuice/aeri/blob/v0.5.1/src/ui/song_sound.rs) esas alındı. Prism kendi 48 kHz stereo işlemcisini kullanır. Seslerin birebir aynı olduğu iddia edilmiyor. |
| Şarkıya özel ses | Ayarları tek parçada hatırla. Seçim kaldırılınca genel ses geri gelir. | [Aeri’nin hız işlemesi](https://github.com/grapedjuice/aeri/blob/v0.5.1/src/audio/tempo.rs) ve Prism’in perde düzeltmesi farklıdır. Uç ayarlarda kısa gecikme ve doku değişimi duyulabilir. |
| Döngü | Kapaktan türetilen nokta ana pencere, Studio ve mini oynatıcıda etkin durumu belirtir. | Bildirim açılmaz. A–B döngüsü önceliklidir. Kapak yoksa varsayılan renk kullanılır. |
| Katalog | Hesaba özel seçimler, beğeniler, geçmiş, hızlı seçimler, albümler, listeler ve sanatçılar. Öneriler ilk sayfada farklı kapaklara öncelik verir. | Kişisel raflar, okunabilen hesap sayfalarına bağlıdır. Sanatçı görseli yoksa baş harfler kullanılır. |
| Arama | Ctrl+K ile geçmiş, öneriler, şarkılar, sanatçılar ve albümler. Oklar, Enter ve Esc desteklenir. | [Aeri komut araması](https://github.com/grapedjuice/aeri/blob/v0.5.1/src/ui/palette.rs) için Prism’de karşılık Ctrl+Shift+P’dir. Arama geçmişi yalnızca oturum boyunca tutulur. |
| Sözler | Mikrofon veya Ctrl+L ile aynı pencerede sözler. Satıra tıklama, kaydırma, takibe dönüş ve iki ses için zaman kodları. | [Aeri’nin söz görünümüne](https://github.com/grapedjuice/aeri/blob/v0.5.1/src/ui/karaoke.rs) benzeyen etkileşimler yerel zaman çizelgesine bağlıdır. Gömülü oynatıcının konumu alınmaz. |
| Hesap | Resmî giriş penceresi, son listeyi koruyan yenileme, yerel liste etiketleri ve ayrı resmî düzenleyici. | Düzenleyiciyi kapatmak yazma onayı sayılmaz. Kişisel kitaplıkla uçtan uca test yapılmadı. |
| Discord | Oturum paylaşımı ve kapak adresi için bağımsız izinler. | Yerel dosya, hesap seçimi ve gömülü oynatma hariç. Canlı Discord görünümü doğrulanmadı. |

## Erişim reddi

Aeri [403 durumunu ayırıyor](https://github.com/grapedjuice/aeri/blob/v0.5.1/src/stream.rs#L1320-L1326). [Kurtarma akışında](https://github.com/grapedjuice/aeri/blob/v0.5.1/src/stream.rs#L1055-L1086) yenileme, yanıt vermeyen sunucu ve kalıcı hata ayrı ele alınıyor. Kod tüm 403 sonuçlarının çözüleceğini garanti etmiyor.

Prism oynatıcı yanıtı ile medya sunucusunun hatasını ayırır. Süre dolduğu anlaşılırsa en fazla bir kez yeni kaynak ister. Süresi dolmamış 401 veya 403 yanıtında aynı isteği tekrarlamaz. Kullanıcının seçtiği parça için resmî Music sayfasını ana pencereye yerleştirebilir. Sıradaki parça hazırlanırken ret gelirse kalan sıra korunur ve kullanıcıdan seçim beklenir. WebView2’deki sessize alma, yenileme ve geri dönme işlemleri yerel ses motorundan bağımsızdır. Etkin oynatma her zaman hizmetin kendi denetimlerine ve izinlerine bağlıdır.
