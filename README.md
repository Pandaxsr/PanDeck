# PanDeck

iPad, iPhone veya başka bir telefonu Windows bilgisayar için tuş paneline çevirir. Tek bir `PanDeck.exe` çalışır, cihaz tarayıcıdan bağlanır; hesap veya bulut gerekmez. Uygulama açma, kısayollar, ses, OBS, çalan şarkı, bilgisayar bilgileri ve sıralı işler tek dokunuşla yapılır.

[PanDeck.exe dosyasını indir](https://github.com/Pandaxsr/PanDeck/releases/latest), kalıcı bir klasöre koy ve aç. Exe ücretli bir Windows imzası taşımadığı için Windows ilk açılışta uyarabilir; istersen [kaynaktan derle](#derleme). Açılan sayfadaki karekodu telefon veya iPad ile okut, kodu gir.

Saatin yanındaki simgeye **sol tık** adresi ve kodu, **sağ tık** menüyü açar: Cihazlar ve yedek, Duraklat, Windows ile başlat, yeni sürümü haber ver, ayar klasörü, bütün cihazları sil, çıkış.

Ayarlar `%APPDATA%\DeckPanel` klasöründedir (programın eski adı; `config.json`, günlük: `deckpanel.log`). İlk açılışta exe'nin yanında `config.json` varsa oradaki tuşlar ve eşleşmeler içeri alınır. Başkasına yalnızca exe'yi ver; `data/devices.json` senin cihazlarının erişimini taşır.

## Güvenlik

- Yeni cihaz yalnızca bilgisayarda kod ekranı açıkken eşleşir. Beş yanlış denemede kod değişir ve bir dakika beklenir.
- Yalnızca yerel ağdan bağlantı kabul edilir. Bağlantı sayısı, istek boyutu ve süresi sınırlıdır; başka sitelerden ve başka alan adlarından gelen istekler reddedilir.
- Eşleşmiş bir cihaz bilgisayara tuş gönderebilir; kaybolan veya elden çıkan cihaz için simgeye sağ tıklayıp **Cihazlar ve yedek** sayfasından yalnızca onu sil. Cihazların adı ve son görülme zamanı `cihazlar.json` dosyasındadır.
- Cihaz silme ve yedek yükleme yalnızca bilgisayarın kendisinden yapılır; eşleşmiş bir telefon bunlara ulaşamaz.
- Bağlantı şifreli değildir (`http`). Tanımadığın kişilerin bulunduğu ağlarda (kafe, okul, otel) paneli kullanma: simgeye sağ tıklayıp **Çıkış** de. **Duraklat** yeterli değildir.

## Evin dışından kullanma

Bilgisayara ve telefona [Tailscale](https://tailscale.com/download) kurup ikisinde de aynı hesapla giriş yap. Sonra simgeye sol tıkla, **Her yerden** sekmesindeki karekodu okut ve kodu gir. Bu adres evde de çalışır. Modemde port açma; panel internete açık olmaz. Bilgisayarın açık ve uyanık olması gerekir.

## Ana sayfa ve widget'lar

2.13'ün ilk açılışında başa bir **Ana sayfa** eklenir: saat, hava, çalan şarkı, yapılacaklar, odak sayacı, ses, bilgisayar özeti ve ilk altı tuşun. Diğer sayfalara dokunulmaz, eski hali `config.2.12.json` dosyasında durur. Silersen geri gelmez; istediğinde **+ Sayfa** ile yeniden eklenir.

**Düzenle > + Ekle** her sayfaya tuş veya widget koyar. Dokununca ayarı açılır, sürükleyince yeri, sağ alt köşesinden çekince boyutu değişir. Telefon dik tutulduğunda sütun sayısı kendiliğinden azalır.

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
| `bosluk` | Boş yer | |

Hava bilgisi [Open-Meteo](https://open-meteo.com) sitesinden gelir. Siteye aradığın şehir adı ve seçtiğin şehrin konumu gider. Hava kutusu eklemezsen ve şehir aramazsan PanDeck bu siteye bağlanmaz.

## Görünüm

**Düzenle > Görünüm**: on iki tema, sekiz vurgu rengi, üç tuş biçimi ve üç köşe biçimi. Seçim bütün cihazlarda geçerlidir. Tek bir tuşun rengi kendi ayarından değişir. Dosyada: `"look": { "theme": "studyo", "accent": "amber", "keys": "renkli", "corners": "yumusak" }`.

## Sayfalar


Sola veya sağa kaydır ya da alttaki sekmelere dokun. Her cihaz son baktığı sayfayı hatırlar. Birden çok sayfa varken tuşlar parmak kalkınca basar, böylece kaydırırken yanlışlıkla basılmaz.

**Düzenle**'de **+ Sayfa** boş veya hazır (Ana sayfa, Müzik, Yayın, Premiere, Photoshop, Bilgisayar ve kurulu uygulamalarınki) sayfa ekler. En fazla 20 sayfa olabilir. **Sayfa ayarı** adını ve sırasını değiştirir veya siler. Bir tuşu başka sayfaya taşımak için tuşa dokunup **Sayfa** alanını değiştir.

**Sayfa ayarı > Bu program öne gelince aç** sayfayı bir programa bağlar; o program öne geçince panel sayfaya kendiliğinden geçer. Bağlı sayfası olmayan programda panel olduğu yerde kalır. Kilit simgesi sayfayı yalnızca o cihazda sabitler. Hesap Makinesi gibi bazı Microsoft Store uygulamaları bağlanamaz. Dosyada bu alanın adı `auto`, örneğin `"Photoshop.exe"`; birden çok program `|` ile ayrılır.

Sayfasız eski ayarlar ilk açılışta "Genel" sayfasına geçer ve kurulu programların hazır sayfaları eklenir. Eski hali `config.sayfasiz.json` dosyasında durur.

## Uygulama sayfaları

**Düzenle > + Sayfa** listesinde kurulu uygulamalar için hazır sayfalar vardır: Micup, Discord, Teams, Zoom, Google Meet, Tarayıcı, Spotify, VS Code, Blender, Unity. Uygulama öne gelince sayfası kendiliğinden açılır (Google Meet hariç; tarayıcı sekmesi ayırt edilemez).

Buradaki kısayollar programların varsayılanlarıdır ve yalnızca kendi programına gönderilir; program önde değilse tuş hata verir. Micup'ın mikrofon ve kulaklık tuşu, Micup arkadayken de çalışır.

**Micup'ta bir kez yapılacak:** kamera ve kanaldan ayrılma işlemlerine Micup'ta hazır kısayol yoktur. Micup'ın ayarlarındaki tuş atamaları bölümünde bu işlemi ekle, kısayol beklerken paneldeki aynı adlı tuşa dokun. Tuşlar: kamera `Ctrl+Shift+F9`, ayrılma `Ctrl+Shift+F11`. Mikrofon ve kulaklık için kendi kısayolunu atadıysan Micup hazır olanları kapatır; `Ctrl+Shift+M` ve `Ctrl+Shift+D` satırlarını ayrıca ekle.

**Ekran paylaş** tuşunun kısayolu yoktur; panel Micup'ı öne getirip kendi paylaşma düğmesine basar, ekranı bilgisayarda seçersin. Yeniden basınca paylaşımı bitirir.

**Bilgisayar mikrofonu** tuşu bağlı bütün mikrofonları kapatır; hangi program açık olursa olsun çalışır ve durumunu gösterir. **Program sesi** tuşu yalnızca bir programın sesini kapatır.

## Ses

Alttaki nabız simgesi bilgisayar ekranını açar: sıcaklık, kullanım, bellek, disk, ağ, pil ve en çok kaynak kullananlar. Aynı bilgiler tuş olarak da eklenir (dosyada `"pc": "cpu-temp"`; değerler `cpu-temp`, `cpu`, `gpu-temp`, `gpu`, `ram`, `vram`). Yalnızca bir panel açıkken ölçülür. İşlemci sıcaklığı Windows'un sıcaklık algılayıcısından, son 6 saniyenin ortalamasıdır; her bilgisayarda bulunmaz. Ekran kartı sıcaklığı yalnızca NVIDIA'da okunur.

Kurgu tekerleği (dosyada `"jog": "premiere"`) Premiere'de kare kare, beşer kare veya kesim kesim ilerler; yalnızca Premiere öndeyken çalışır. Beşli adım Premiere'in Shift+ok ayarını kullanır (varsayılan 5 kare); o ayar değiştirildiyse hızlı çevirmede yol da değişir.

Ses çıkışı tuşu hoparlör ve kulaklık arasında geçer: dosyada `"output": "Hoparlör (Realtek(R) Audio)|Kulaklık (USB Audio)"`, bağlı olanların hepsini dolaşmak için `"output": "hepsi"`. Adlardaki `3- ` gibi giriş numarası yazılmaz.

Güç tuşları (dosyada `"power": "lock"`, `"sleep"` veya `"shutdown"`) basınca cihazda onay sorar. Kapatma zorlanmaz; kaydedilmemiş iş varsa Windows bilgisayarda sorar.

Sıcaklık uyarısı: işlemci veya ekran kartı 10 saniye sınırda kalırsa açık her panelin üstünde uyarı çıkar, 5 derece altına inip 10 saniye kalınca kalkar. **Tamam** denen uyarı o cihazda en az 10 dakika yinelenmez. Sınırlar bilgisayar ekranından seçilir (dosyada `"alert": { "cpu": 95, "gpu": 85 }`, `0` kapatır). Ekran kartı boştayken sıcaklığı sorulmaz ki uyuyabilsin.

Alttaki kaydırıcı simgesi ses ekranını açar: genel ses ve o sırada ses açmış programlar. Çubuğu sağa sola sürükle, yandaki simge sesi kapatır. Liste kendiliğinden güncellenir. Üstte o anda çalan şarkı, kapağı ve kontrolleri görünür (Spotify, tarayıcılar ve Windows medya denetimlerini kullanan oynatıcılar).

## Yeni sürüm

Panel açılışta ve günde bir kez GitHub'daki [sürümler](https://github.com/Pandaxsr/PanDeck/releases) sayfasına bakar ve yeni sürüm varsa saatin yanında haber verir. Habere tıklayıp **Güncelle** deyince yeni sürümü indirir, kurar ve kendini yeniden açar; basmadan hiçbir şey indirilmez. Düğme yalnızca bilgisayarda vardır.

- Yalnızca yayımlayanın anahtarıyla imzalanmış dosya kurulur (`PanDeck.imza`). İmza sürüm numarasını da kapsar, eski bir sürüm yeni diye kurulamaz.
- Yeni sürüm açılmazsa eskisi kendiliğinden geri gelir. Önceki exe, programın yanında `-onceki.exe` adıyla kalır.
- İstek GitHub'a gider ve bilgisayarın IP adresinden başka kişisel bilgi taşımaz. Kapatmak için simgeye sağ tıklayıp **Yeni sürümü haber ver** işaretini kaldır (dosyada `"updates": false`).
- Kendi derlemeni dağıtacaksan `src/update.rs` içindeki adresi ve açık anahtarı değiştir.

## Yedek

**Cihazlar ve yedek > Yedeği indir** sayfaları, tuşları, görünümü ve sıcaklık sınırlarını tek dosyaya kaydeder; başka bilgisayarda **Yedekten yükle** ile açılır. Cihazlar, yapılacaklar ve port yedeğe girmez. Yüklemeden önce dosyanın özeti gösterilir: program veya dosya açan, art arda tuşlara basan ve bu bilgisayarda çalışmayacak tuşlar ayrıca listelenir. Önceki ayarlar `config.yukleme-oncesi.json` dosyasında kalır, **Son yüklemeyi geri al** ile döner.

## Tuşları cihazdan değiştirme

Sağ alttaki **Düzenle**'ye dokun. Tuşa dokununca ayarları açılır, sürükleyince yeri değişir, **+ Ekle** yenisini açar. Her değişiklik hemen kaydedilir; bir önceki hali `config.yedek.json` dosyasında durur.

Cihazdan uygulama, web sitesi, kısayol, medya, OBS ve başka sayfaya giden tuş eklenebilir. Klasör, dosya ve çok adımlı kısayollar yalnızca aşağıdaki gibi `config.json` ile eklenir.

## Tuşları dosyadan değiştirme

Sayfalar `config.json` dosyasındaki `pages` listesindedir. Her sayfada `name`, `columns` ve `buttons` bulunur. Kaydettiğinde cihazlar birkaç saniye içinde kendini yeniler.
Port değişikliği için PanDeck'i yeniden başlat.

| Alan | Anlamı | Örnek |
|---|---|---|
| `label` | Tuşun yazısı | `"Blender"` |
| `app` | Başlat menüsündeki tam ad | `"Blender 5.3"` |
| `open` | Dosya, klasör veya web adresi | `"https://youtube.com"`, `"D:\\Projeler"` |
| `keys` | Kısayol (AutoHotkey yazımıyla) | `"^+s"` |
| `obs` | OBS işlemi (aşağıda) | `"record"` |
| `icon` | Simge adı veya tek bir harf/emoji | `"copy"` |
| `page` | Bu adlı sayfaya geçer | `"Yayın"` |
| `widget`, `option` | Widget (yukarıdaki tablo) | `"saat"` |
| `w`, `h` | En (1-6) ve boy (1-4), kutu olarak | `2` |
| `color` | `gri`, `kirmizi`, `turuncu`, `sari`, `yesil`, `turkuaz`, `mavi`, `mor`, `pembe` | `"mavi"` |
| `mic` | Bütün mikrofonları kapatır/açar | `"hepsi"` |
| `mute` | Bir programın sesini kapatır/açar | `"Spotify.exe"` |
| `steps` | Birkaç işi sırayla yapar (aşağıda) | `[{ "app": "OBS Studio" }, { "wait": "2" }]` |
| `share` | Programın ekran paylaşma düğmesine basar | `"Micup.exe"` |
| `option` (`keys` ile) | Kısayolun gideceği program; başına `arka:` yazılırsa program arkadayken de gönderilir | `"arka:Micup.exe"` |
| `repeat` | Basılı tutunca tekrarla | `true` |

Her kutuda `app`, `open`, `keys`, `obs`, `mic`, `mute`, `share`, `page`, `widget` veya `steps` alanlarından yalnızca biri olmalı.

**Kurulum:** Düzenle > + Ekle > Uygulama kur. Kurulu uygulamaların sayfasını ve eksik tuşlarını ekler; var olan tuşlara ve sahnelere dokunmaz. OBS'te WebSocket bağlantısını (OBS kapalıyken), Tekrar Oynatma Arabelleği ayarını ve hazır sahneleri de kurar. Micup ve Discord'un tuş atamaları dışarıdan yazılamaz; kılavuzdaki düğmeler, program tuş beklerken kısayolu gönderir.

**Basılı tutunca ikinci iş:** Tuşa `"hold": { "label": "Sağırlaştır", "keys": "^+d" }` eklenirse kısa dokunuş tuşun kendi işini, yarım saniye basılı tutmak bu işi yapar. İçinde tuşlarla aynı alanlar kullanılır; `pc`, `widget` ve `wait` olamaz. İkinci işi olan tuşta `repeat` çalışmaz.

**Sıralı işler:** `steps` listesinde en çok 12 adım olur ve sırayla yapılır. Adımlarda `app`, `open`, `keys`, `obs`, `output`, `mic`, `mute`, `share` ve `wait` (0.1-60 saniye) kullanılabilir. `mic`, `mute` ve OBS'in `record`, `mic`, `stream`, `replay`, `source` işlemlerine `"to": "ac"` veya `"to": "kapat"` eklenirse o anki durum ne olursa olsun aynı sonuç alınır. Bir adım olmazsa sıra durur. Güç işlemleri onay istediği için sıraya konamaz; `stream` ise sırada onaysız çalışır.

```json
{ "label": "Yayına başla", "icon": "start", "steps": [{ "app": "OBS Studio" }, { "obs": "scene", "scene": "Oyun" }, { "mic": "hepsi", "to": "ac" }, { "obs": "record", "to": "ac" }] }
```

Kısayol işaretleri: `^` Ctrl, `+` Shift, `!` Alt, `#` Windows. Özel tuşlar süslü parantezle yazılır: `{Enter}`, `{F5}`, `^{Tab}`.

Tuş renkleri kendiliğinden gelir: uygulama tuşu simgesinin baskın rengini, hazır simgeli tuş işlev grubunun rengini alır (`web/app.js` içinde `HUES`).

Hazır simgeler: `prev`, `play`, `next`, `volume-down`, `volume-up`, `mute`, `screenshot`, `copy`, `paste`, `desktop`, `scene`, `record`, `pause`, `mic`, `globe`, `folder`, `star`, `game`, `chat`, `music`, `code`, `save`, `undo`, `redo`, `search`, `left`, `right`, `cut`, `trim-left`, `trim-right`, `transition`, `trash`, `export`, `cursor`, `move`, `brush`, `eraser`, `lasso`, `crop`, `text`, `layer`, `transform`, `deselect`.

## OBS tuşları

Bir kez OBS'te **Araçlar > WebSocket Sunucu Ayarları > WebSocket sunucusunu etkinleştir** seçeneğini aç. Parola OBS'in kendi ayar dosyasından okunur.

| `obs` | İşlem |
|---|---|
| `scene` | `scene` alanındaki sahneye geçer (ad OBS'tekiyle birebir aynı olmalı) |
| `record` | Kaydı başlatır/durdurur |
| `record-pause` | Kaydı duraklatır/sürdürür |
| `stream` | Canlı yayını başlatır/bitirir, önce onay sorar |
| `replay` | Son anları dosyaya kaydeder; tutma kapalıysa başlatır. OBS'te Ayarlar > Çıkış bölümünden Tekrar Oynatma Arabelleği etkin olmalı |
| `source` | `source` alanındaki kaynağı gösterir/gizler; `scene` yazılmazsa o an açık olan sahnede |
| `mic` | Mikrofonu kapatır/açar. Başka bir ses kaynağı için `input` alanına adını yaz |


## Derleme

Gerekenler: Windows, [Rust](https://rustup.rs) (`x86_64-pc-windows-gnu`), Python 3 ve Git Bash.

```bash
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
./derle.sh        # PanDeck.exe üretir
./derle.sh test   # testler
```

## Düzen

| Yol | İçerik |
|---|---|
| `src/` | Sunucu, eşleştirme, tuş işleri ve Windows bağlantıları (Rust) |
| `web/` | Cihazda açılan arayüz; exe'nin içine gömülür |
| `tools/` | Derleme yardımcıları: simge ve sürüm bilgisi, import denetimi |

Kendi `config.json` ve `devices.json` dosyalarını hata bildirimine ekleme; `devices.json` cihazlarının erişimini taşır.

PanDeck; OBS, Discord, Micup, Adobe, Spotify ve adı geçen diğer ürünlerden bağımsızdır. Adlar yalnızca uyumluluğu anlatmak içindir.

## Lisans

[MIT](LICENSE). Kullanılan Rust kütüphaneleri kendi lisanslarına tabidir.
