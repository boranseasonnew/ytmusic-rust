use std::sync::{
    atomic::{AtomicUsize, Ordering},
    LazyLock,
};
pub static LANGS: LazyLock<Vec<Vec<&str>>> = LazyLock::new(|| {
    include_str!("labels.txt")
        .lines()
        .map(|s| s.split('|').collect())
        .collect()
});
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
fn index(raw: &str) -> usize {
    let code = raw.split(['-', '_', '.']).next().unwrap_or("");
    LANGS
        .iter()
        .position(|l| l[0].eq_ignore_ascii_case(code))
        .unwrap_or(0)
}
pub fn choose(raw: &str) {
    let i = if raw == "auto" {
        index(&sys_locale::get_locale().unwrap_or_default())
    } else {
        index(raw)
    };
    ACTIVE.store(i, Ordering::Relaxed)
}
pub fn lang() -> &'static str {
    LANGS[ACTIVE.load(Ordering::Relaxed)][0]
}
pub fn t(key: &str) -> &str {
    let i = ACTIVE.load(Ordering::Relaxed);
    if i == 1 {
        return key;
    }
    if let Some(n) = LANGS[1].iter().position(|&k| k == key) {
        return LANGS[i][n];
    }
    english(key)
}
pub fn both(tr: &'static str, en: &'static str) -> &'static str {
    let translated = t(tr);
    if lang() == "tr" || translated != tr {
        translated
    } else {
        en
    }
}
fn english(key: &str) -> &str {
    match key{
        "Sıradaki"=>"Up next","Sıra boş"=>"The queue is empty","Dosya ekle"=>"Add files","Büyüt"=>"Expand",
        "Odak"=>"Focus","Kapak"=>"Cover","Döngü"=>"Repeat","Takibe dön"=>"Follow lyrics",
        "Yerel dosya"=>"Local file","Sessiz önizleme"=>"Silent preview","Zamanlı sözler için LRC aç"=>"Open a timed lyrics file",
        "Mini oynatıcı"=>"Mini player","Kısayollar"=>"Shortcuts","Oynatma"=>"Playback","Görünüm"=>"Appearance",
        "Ses ve EQ"=>"Audio & EQ","Temalar"=>"Themes","Ayarlarda ara"=>"Search settings","Çeviri"=>"Translation",
        "Çeviri aç"=>"Open translation","Zaman farkı"=>"Time offset","Yazı boyutu"=>"Text size","Pasif satır parlaklığı"=>"Inactive line brightness",
        "Satırları ortala"=>"Center lines","Harf dalgası"=>"Letter motion","Uzun vurgularda parıltı"=>"Glow on long notes",
        "Ekranın yenileme hızını kullan"=>"Match refresh rate","Arka plan hareketi"=>"Background motion",
        "Arka plan hızı"=>"Background speed","Arka plan parlaklığı"=>"Brightness","Yalnızca sözler"=>"Lyrics only",
        "Sırayı ve konumu hatırla"=>"Remember local files and position","Uyku zamanlayıcısı"=>"Sleep timer",
        "Performans modu"=>"Power saving","Tekerlek ses adımı"=>"Scroll volume step","Parçayı tekrarla"=>"Repeat track",
        "A–B aralığını tekrarla"=>"Loop A–B","Sıfırla"=>"Reset","Her zaman üstte"=>"Always on top","Sonraki satırı göster"=>"Show next line",
        "Eşleşen ayar yok"=>"No matching settings","Satır aralığını tekrarla"=>"Repeat passage","İki satıra sağ tık"=>"Right-click two lines",
        "Oynat / duraklat"=>"Play / pause","Boşluk"=>"Space","5 saniye geri / ileri"=>"Seek ±5 seconds","Tam ekran"=>"Fullscreen",
        "Odaktan çık"=>"Leave focus mode","Sesi ayarla"=>"Volume","Kapakta tekerlek"=>"Scroll over cover",
        "Satıra git"=>"Seek to line","Satıra tıkla"=>"Click a line","Sistem genelinde kısayollar"=>"Global shortcuts",
        "Yeni parçalarda kelime zamanlı LRC öncelikli"=>"Prefer word timing on new tracks",
        "Pencere"=>"Window","Düz"=>"Flat","Akrilik"=>"Acrylic","İşaretle  B"=>"Mark  B","İşareti sil"=>"Unmark",
        "Tema galerisi"=>"Theme gallery","Yeni tema"=>"New theme","Kapak renkleri"=>"Cover colors",
        "Dalga biçimini göster"=>"Show waveform","Parça geçişi"=>"Transitions","Çapraz geçiş"=>"Crossfade","Parçaya özel EQ"=>"Track EQ",
        "Özel"=>"Custom","Bas"=>"Bass","Tiz"=>"Treble","Orta"=>"Mid","Kazanç"=>"Gain","Vokal"=>"Voice","Canlı"=>"Live",
        "Başlık"=>"Title","Metin"=>"Text","Süre"=>"Duration","İçe aktar"=>"Import","Dışa aktar"=>"Export",
        "Kaydet ve uygula"=>"Save and apply","Sil"=>"Delete","Uygula"=>"Apply","İptal"=>"Cancel",
        "Bu parçanın EQ ayarını sıfırla"=>"Reset EQ for this track","Ayarları kullanmak için bir ses dosyası aç."=>"Start a track to use its EQ.",
        "Geçiş için döngüyü kapat."=>"Turn off repeat to crossfade.","Sıra menüsünden bir parça daha ekle."=>"Add a track to the queue.",
        "0 sn ile kesintisiz geçiş. Tekrar ve A–B döngüsü geçişi durdurur."=>"Set to 0 for gapless playback. Repeat and A–B override crossfade.",
        "Son satıra sağ tıkla   ×"=>"Right-click the last line   ×",
        "Tema adı"=>"Theme name","İlk renk"=>"First color","İkinci renk"=>"Second color","Vurgu"=>"Accent",
        "Kaldır"=>"Remove","JSON içe aktar"=>"Import JSON","Kendi temam"=>"My theme",
        "Discord • Canlı önizleme"=>"Discord • Live preview","Bu oturumda Discord ile paylaş"=>"Share on Discord this session",
        "Metni değiştirirsen paylaşım kapanır."=>"Changing text disables sharing.",
        "Yüksek seslerde bozulma duyarsan kazancı azalt."=>"If you hear clipping, lower the gain.",
        "Parlak arka planlar sözlerin okunabilmesi için otomatik koyulaştırılır. JSON dosyaları en fazla 4 KB olabilir."=>"Bright backgrounds are dimmed for readability. Maximum JSON size is 4 KB.",
        "Ctrl + Alt + P oynatır, N ilerletir, M mini pencereye geçer."=>"Ctrl + Alt + P plays, N skips, M toggles the mini player.",
        "Çeviri için zamanlı bir dosya seç veya parçanın yanına ad.tr.lrc ekle."=>"Select a timed translation or place a track.en.lrc file beside the audio.",
        "Dosya yollarını bu cihazda saklar. Açılışta müzik duraklatılır."=>"Stores local paths on this device. Playback starts paused.",
        "B seç"=>"Set B","A seç"=>"Set A","Gizlilik"=>"Privacy","Dil"=>"Language",
        "Cihaz dili"=>"Device language","Yeni parçalarda sözleri ara"=>"Find lyrics on new tracks",
        "Arama başarısız"=>"Search failed","Sıra dolu (100)"=>"Queue full (100)",
        _=>key
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_navigation() {
        assert_eq!(LANGS.len(), 21);
        assert_eq!(index("ar-SA"), 0);
        assert_eq!(index("TR_tr"), 1);
        for (i, lang) in LANGS.iter().enumerate() {
            assert_eq!(index(lang[0]), i);
            assert_eq!(lang.len(), 130);
            assert!(lang.iter().all(|s| !s.is_empty()))
        }
    }
}
