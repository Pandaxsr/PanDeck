# Ayar dosyası

[← PanDeck](../README.md)

Tuşların çoğunu cihazdaki **Düzenle** ekranından ekleyebilirsin. Klasör veya dosya açma ve elle yazılan kısayollar gibi birkaç ayar `config.json` ile yapılır.

- [Dosya nerede](#dosya-nerede)
- [Sayfalar](#sayfalar)
- [Tuş alanları](#tuş-alanları)
- [Kısayol yazımı](#kısayol-yazımı)
- [Ekran düzeni](#ekran-düzeni)
- [Sıralı işler](#sıralı-işler)
- [Basılı tutunca ikinci iş](#basılı-tutunca-ikinci-iş)
- [OBS](#obs)
- [Widget'lar](#widgetlar): [bekleme ekranı](#bekleme-ekranı), [bilgisayarın masaüstünde](#bilgisayarın-masaüstünde)
- [Ses, güç ve bilgisayar](#ses-güç-ve-bilgisayar)
- [Görünüm ve diğer ayarlar](#görünüm-ve-diğer-ayarlar)
- [Micup](#micup)
- [Hazır simgeler](#hazır-simgeler)

## Dosya nerede

Simgeye sağ tıklayıp **Ayar klasörünü aç** de. Ayarlar `%APPDATA%\DeckPanel` klasöründedir (programın eski adı).

| Dosya | İçerik |
|---|---|
| `config.json` | Sayfalar, tuşlar, görünüm |
| `config.yedek.json` | Cihazdan yapılan son değişiklikten önceki hali |
| `devices.json` | Eşleşmiş cihazların erişimi; **kimseyle paylaşma** |
| `cihazlar.json` | Cihazların adı ve son görülme zamanı |
| `liste.json` | Yapılacaklar |
| `not.txt` | Hızlı not |
| `masaustu.json` | Masaüstü widget'larının yeri |
| `raf.json` | Geri sayım ve hızlı başlat |
| `giden` | Telefona gönderilmeyi bekleyen dosyalar; PanDeck kapanınca silinir |
| `deckpanel.log` | Günlük |

Dosyayı kaydettiğinde cihazlar birkaç saniye içinde yenilenir. Yalnızca `port` değişikliği için PanDeck'i yeniden başlat. İlk açılışta exe'nin yanında bir `config.json` varsa oradaki tuşlar ve eşleşmeler içeri alınır.

## Sayfalar

`pages` listesinde en fazla 20 sayfa olur:

```json
{
  "pages": [
    {
      "name": "Genel",
      "columns": 5,
      "auto": "Photoshop.exe",
      "buttons": [
        { "label": "Projeler", "icon": "folder", "open": "D:\\Projeler" },
        { "label": "Kaydet", "icon": "save", "keys": "^s" }
      ]
    }
  ]
}
```

| Alan | Anlamı |
|---|---|
| `name` | Sayfanın adı |
| `columns` | Yatay ekrandaki sütun sayısı; dikeyde kendiliğinden ayarlanır |
| `auto` | Bu program öne gelince sayfa açılır; birden çok program `\|` ile ayrılır |
| `buttons` | Tuşlar ve widget'lar |

Yatay geniş ekranda sayfalar altta sekme olarak, telefonda açılır liste olarak görünür.

Hesap Makinesi gibi bazı Microsoft Store uygulamaları `auto` ile bağlanamaz.

## Tuş alanları

Her tuşta `app`, `open`, `keys`, `obs`, `mic`, `mute`, `share`, `layout`, `page`, `widget` veya `steps` alanlarından yalnızca biri olmalı. Güç, ölçüm, ses çıkışı ve kurgu tekerleği tuşlarının alanları [aşağıda](#ses-güç-ve-bilgisayar).

| Alan | Anlamı | Örnek |
|---|---|---|
| `label` | Tuşun yazısı | `"Blender"` |
| `app` | Başlat menüsündeki tam ad | `"Blender 5.3"` |
| `open` | Dosya, klasör veya web adresi | `"https://youtube.com"`, `"D:\\Projeler"` |
| `keys` | Kısayol (AutoHotkey yazımıyla) | `"^+s"` |
| `obs` | OBS işlemi ([liste](#obs)) | `"record"` |
| `icon` | Simge adı veya tek bir harf/emoji | `"copy"` |
| `page` | Bu adlı sayfaya geçer | `"Yayın"` |
| `widget`, `option` | Widget ([liste](#widgetlar)) | `"saat"` |
| `w`, `h` | En (1-6) ve boy (1-4), kutu olarak | `2` |
| `color` | `gri`, `kirmizi`, `turuncu`, `sari`, `yesil`, `turkuaz`, `mavi`, `mor`, `pembe` | `"mavi"` |
| `mic` | Bütün mikrofonları kapatır/açar | `"hepsi"` |
| `mute` | Bir programın sesini kapatır/açar | `"Spotify.exe"` |
| `layout` | Pencereleri ekranlara dizer ([ayrıntı](#ekran-düzeni)) | `"brave.exe>1>0,0,50,100>Brave"` |
| `steps` | Birkaç işi sırayla yapar ([ayrıntı](#sıralı-işler)) | `[{ "app": "OBS Studio" }, { "wait": "2" }]` |
| `share` | Programın ekran paylaşma düğmesine basar | `"Micup.exe"` |
| `option` (`keys` ile) | Kısayolun gideceği program; başına `arka:` yazılırsa program arkadayken de gönderilir | `"arka:Micup.exe"` |
| `repeat` | Basılı tutunca tekrarla | `true` |

## Kısayol yazımı

| İşaret | Tuş | Örnek |
|---|---|---|
| `^` | Ctrl | `^c` |
| `+` | Shift | `^+s` |
| `!` | Alt | `!{Tab}` |
| `#` | Windows | `#d` |
| `{ }` | Özel tuş | `{Enter}`, `{F5}`, `^{Tab}` |

## Ekran düzeni

`layout` alanında pencereler `|` ile ayrılır, en çok 10 tane olur. Her biri `program>ekran>sol,üst,en,boy>uygulama` biçimindedir:

```json
{ "label": "Çalışma", "icon": "layout", "layout": "brave.exe>1>0,0,50,100>Brave|Code.exe>2>0,0,100,100>Visual Studio Code" }
```

- **Ekran:** `1` asıl ekrandır, diğerleri soldan sağa sayılır. Bağlı olmayan ekran atlanır.
- **Yer:** Ekranın yüzdesidir; `0,0,100,100` tam ekran yapar. En küçük boyu bölmeden büyük olan program taşabilir.
- **Uygulama:** Başlat menüsündeki adıdır, program kapalıysa bununla açılır; boş bırakılabilir.
- Aynı program iki kez yazılırsa ikinci açık penceresi kullanılır; yeni pencere açılmaz.

## Sıralı işler

`steps` listesinde en çok 12 adım olur ve sırayla yapılır. Adımlarda `app`, `open`, `keys`, `obs`, `output`, `mic`, `mute`, `share`, `layout` ve `wait` (0.1-60 saniye) kullanılabilir. `mic`, `mute` ve OBS'in `record`, `mic`, `stream`, `replay`, `source` işlemlerine `"to": "ac"` veya `"to": "kapat"` eklenirse o anki durum ne olursa olsun aynı sonuç alınır. Bir adım olmazsa sıra durur. Güç işlemleri onay istediği için sıraya konamaz; `stream` ise sırada onaysız çalışır.

```json
{ "label": "Yayına başla", "icon": "start", "steps": [{ "app": "OBS Studio" }, { "obs": "scene", "scene": "Oyun" }, { "mic": "hepsi", "to": "ac" }, { "obs": "record", "to": "ac" }] }
```

## Basılı tutunca ikinci iş

Tuşa `"hold": { "label": "Sağırlaştır", "keys": "^+d" }` eklenirse kısa dokunuş tuşun kendi işini, yarım saniye basılı tutmak bu işi yapar. İçinde tuşlarla aynı alanlar kullanılır; `pc`, `widget` ve `wait` olamaz. İkinci işi olan tuşta `repeat` çalışmaz.

## OBS

| `obs` | İşlem |
|---|---|
| `scene` | `scene` alanındaki sahneye geçer (ad OBS'tekiyle birebir aynı olmalı) |
| `record` | Kaydı başlatır/durdurur |
| `record-pause` | Kaydı duraklatır/sürdürür |
| `stream` | Canlı yayını başlatır/bitirir, önce onay sorar |
| `replay` | Son anları dosyaya kaydeder; tutma kapalıysa başlatır. OBS'te Ayarlar > Çıkış bölümünden Tekrar Oynatma Arabelleği etkin olmalı |
| `source` | `source` alanındaki kaynağı gösterir/gizler; `scene` yazılmazsa o an açık olan sahnede |
| `mic` | Mikrofonu kapatır/açar. Başka bir ses kaynağı için `input` alanına adını yaz |

OBS'te WebSocket sunucusu açık olmalı: **Araçlar > WebSocket Sunucu Ayarları**. **Düzenle > + Ekle > Uygulama kur** bunu OBS kapalıyken kendisi de ayarlayabilir.

## Widget'lar

| `widget` | Ne gösterir | `option` |
|---|---|---|
| `saat` | Saat ve tarih | boş, `saniye` veya `ibre` |
| `hava` | Hava ve tahmin | `"İstanbul\|41.01\|28.95"` |
| `muzik` | Çalan şarkı ve kontrolleri | |
| `ses` | Genel ses veya bütün programlar | boş veya `hepsi` |
| `liste` | Yapılacaklar; bütün cihazlarda aynı, `liste.json` dosyasında | |
| `sayac` | Odak sayacı; her cihazda ayrı | dakika, örneğin `"25"` |
| `sistem` | İşlemci, ekran kartı, bellek | |
| `olcum` | Tek ölçümün grafiği | `cpu-temp`, `cpu`, `gpu-temp`, `gpu`, `ram`, `vram` |
| `takvim` | Bu ay | |
| `not` | Hızlı not; bütün cihazlarda aynı, `not.txt` dosyasında | |
| `obs` | Kayıt süresi, açık sahne, mikrofon ve düşen kareler | |
| `sesli` | Micup'ta bulunduğun ses kanalı, sesteki kişiler ve dokununca girilen diğer kanallar | |
| `gonder` | Cihazdan fotoğraf ve dosya yollar (İndirilenler > PanDeck), yazıyı bilgisayarın panosuna koyar, içindeki bağlantıyı açar | |
| `fare` | Dokunmatik fare: imleç, tıklama, kaydırma, klavye | |
| `bosluk` | Boş yer | |

### Bekleme ekranı

Cihaza bir süre dokunulmayınca büyük saat, hava ve çalan şarkı görünür; ilk dokunuş tuşlara döner. Süre **Düzenle > Görünüm** içinden seçilir ve her cihazda ayrıdır: iPad'de 5 dakika, diğerlerinde kapalı başlar. Hava, paneldeki ilk Hava durumu widget'ının şehrinden gelir.

### Bilgisayarın masaüstünde

Saatin yanındaki simgeye sağ tıkla, **Masaüstü widget'ları > Yerleştir ve boyutlandır** seç. Widget'ları sürükle, sağ alt köşesinden boyutlandır, **Bitti**'ye bas; sonra yerlerinden oynamazlar. Pencerelerin arkasında dururlar, **Ctrl+Alt+W** hepsini öne getirir. Aynı menüden tek tek veya topluca kapatılırlar.

Yerleri `masaustu.json` dosyasında saklanır. **Pano geçmişi** kapalı gelir; açılınca son 12 yazıyı yalnızca bellekte tutar, diske yazmaz ve cihazlara göndermez. **Geri sayım**, **Hızlı başlat** ve **Son dosyalar** yalnızca masaüstünde görünür, cihazlar bunlara ulaşamaz. İlk ikisi `raf.json` dosyasında durur; son dosyalar Windows'un kendi listesinden okunur.

Masaüstü widget'ları Windows'un hazır WebView2 motorunu kullanır; kapalıyken motor da çalışmaz.

## Ses, güç ve bilgisayar

| Alan | Değerler | Not |
|---|---|---|
| `output` | `"Hoparlör (Realtek(R) Audio)\|Kulaklık (USB Audio)"` veya `"hepsi"` | Çıkışlar arasında geçer. Adlardaki `3- ` gibi giriş numarası yazılmaz. |
| `power` | `"lock"`, `"sleep"`, `"shutdown"` | Cihazda onay sorar. Kaydedilmemiş iş varsa Windows bilgisayarda sorar. |
| `pc` | `"cpu-temp"`, `"cpu"`, `"gpu-temp"`, `"gpu"`, `"ram"`, `"vram"` | Tuşta canlı değer gösterir. |
| `jog` | `"premiere"` | Kurgu tekerleği; yalnızca Premiere öndeyken çalışır. |

Kurgu tekerleği kare kare, beşer kare veya kesim kesim ilerler. Beşli adım Premiere'in Shift+ok ayarını kullanır (varsayılan 5 kare); o ayar değiştirildiyse hızlı çevirmede yol da değişir.

## Görünüm ve diğer ayarlar

| Alan | Örnek | Anlamı |
|---|---|---|
| `look` | `{ "theme": "studyo", "accent": "amber", "keys": "renkli", "corners": "yumusak" }` | Tema, vurgu rengi, tuş ve köşe biçimi |
| `alert` | `{ "cpu": 95, "gpu": 85 }` | Sıcaklık uyarısının sınırları; `0` kapatır |
| `updates` | `false` | Yeni sürüm denetimini kapatır |
| `port` | `8787` | Panelin portu |

Sıcaklık uyarısı 10 saniye sınırda kalınca çıkar, 5 derece altında 10 saniye kalınca kalkar. **Tamam** denen uyarı o cihazda en az 10 dakika yinelenmez.

## Micup

Kamera ve kanaldan ayrılma işlemlerine Micup'ta hazır kısayol yoktur. Micup'ın ayarlarındaki tuş atamaları bölümünde bu işlemi ekle, kısayol beklerken paneldeki aynı adlı tuşa dokun. Tuşlar: kamera `Ctrl+Shift+F9`, ayrılma `Ctrl+Shift+F11`. Mikrofon ve kulaklık için kendi kısayolunu atadıysan Micup hazır olanları kapatır; `Ctrl+Shift+M` ve `Ctrl+Shift+D` satırlarını ayrıca ekle.

**Ekran paylaş** tuşunun kısayolu yoktur; panel Micup'ı öne getirip kendi paylaşma düğmesine basar, ekranı bilgisayarda seçersin. Yeniden basınca paylaşımı bitirir.

**Micup kanalları** widget'ı, Micup'ta açık olan sunucunun ses kanallarını ve içindekileri gösterir; bir kanala dokununca ona girersin. Üstündeki düğmeler Micup'ın kendi mikrofon, kulaklık ve ayrılma düğmelerine basar, kısayol gerekmez. En rahat, tek başına bir sayfada okunur: Düzenle'den yeni bir sayfa açıp bu widget'ı ekle. Bilgi, Micup penceresinden Windows'un erişilebilirlik arayüzüyle okunur: hesabına, iletilerine ve Micup'ın sunucularına dokunulmaz, adlar diske yazılmaz. Yalnızca widget ekrandayken okunur. Pencere başka pencerelerin arkasında olabilir; küçültülmüş veya tepsiye gizlenmişse içi güncellenmediği için liste gösterilmez. Kapalı kategorilerin kanalları görünmez.

## Hazır simgeler

`prev`, `play`, `next`, `volume-down`, `volume-up`, `mute`, `screenshot`, `copy`, `paste`, `desktop`, `scene`, `record`, `pause`, `mic`, `globe`, `folder`, `star`, `game`, `chat`, `music`, `code`, `save`, `undo`, `redo`, `search`, `left`, `right`, `cut`, `trim-left`, `trim-right`, `transition`, `trash`, `export`, `cursor`, `move`, `brush`, `eraser`, `lasso`, `crop`, `text`, `layer`, `transform`, `deselect`, `mic-off`, `speaker`, `headphones`, `jog`, `lock`, `sleep`, `power`, `start`, `home`, `clock`, `cloud`, `calendar`, `list`, `timer`, `pulse`, `keyboard`, `mouse`, `photo`, `camera`, `share`, `stream`, `replay`, `eye`, `phone`, `leave`, `hand`, `plus`, `refresh`, `shuffle`, `layout`.

`icon` alanına tek bir harf veya emoji de yazılabilir.
