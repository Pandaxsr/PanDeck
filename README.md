<p align="center"><img src="docs/gorsel/kapak.jpg" alt="PanDeck: tablette ana sayfa, telefonda yayın sayfası" width="100%"></p>

<h1 align="center">PanDeck</h1>

<p align="center">Çekmecede duran tabletini ya da cebindeki telefonu Windows bilgisayarının tuş paneline çevirir.<br>Tek dosya. Hesap yok, bulut yok.</p>

<p align="center">
  <a href="https://github.com/Pandaxsr/PanDeck/releases/latest"><img src="https://img.shields.io/github/v/release/Pandaxsr/PanDeck?label=s%C3%BCr%C3%BCm&color=ffb45e" alt="Son sürüm"></a>
  <img src="https://img.shields.io/badge/Windows-64%20bit-7fb8ff" alt="Windows 64 bit">
  <a href="LICENSE"><img src="https://img.shields.io/badge/lisans-MIT-7fdc94" alt="MIT lisansı"></a>
</p>

<p align="center">
  <a href="https://github.com/Pandaxsr/PanDeck/releases/latest"><b>PanDeck.exe'yi indir</b></a> ·
  <a href="#kurulum">Kurulum</a> ·
  <a href="#kullanım">Kullanım</a> ·
  <a href="#güvenlik">Güvenlik</a> ·
  <a href="#sorun-giderme">Sorun giderme</a> ·
  <a href="docs/ayarlar.md">Ayar dosyası</a>
</p>

---

Bilgisayarda `PanDeck.exe` çalışır, telefonun veya tabletin ona tarayıcıdan bağlanır. Cihaza uygulama kurmazsın. Tuşa dokunursun, iş bilgisayarda yapılır: program açılır, OBS sahnesi değişir, müzik durur, pencereler yerine dizilir.

## Neler yapar

| | |
|---|---|
| **Programlar ve kısayollar** | Program, klasör ve site açar, açık programa kısayol gönderir |
| **OBS** | Sahneleri değiştirir; kaydı, yayını, kaynakları ve mikrofonu yönetir |
| **Ses ve müzik** | Her programın sesini ayrı ayarlar, hoparlör ile kulaklık arasında geçer, çalan şarkıyı gösterir |
| **Ekran düzeni** | Tek tuşla pencereleri kendi ekranına ve yerine dizer |
| **Dokunmatik fare ve klavye** | Koltuktan kalkmadan imleci oynatır, tıklar, yazı yazarsın |
| **Dosya gönderme** | Fotoğraf, dosya ve yazıyı iki yöne de kablosuz yollar |
| **Bilgisayar durumu** | Sıcaklık, kullanım ve belleği gösterir, bilgisayar ısınınca uyarır |
| **Widget'lar** | Saat, hava, takvim, yapılacaklar, not ve odak sayacı; istersen bilgisayarın masaüstünde de |
| **Micup** | Ses kanallarını ve içindekileri gösterir, dokununca kanala girer |

Bir tuş art arda 12 işe kadar yapabilir, basılı tutunca başka bir iş görebilir. Panel, bilgisayarda öne gelen programın sayfasını kendiliğinden de açabilir.

## Kurulum

**1. Bilgisayarda aç.** [PanDeck.exe'yi indir](https://github.com/Pandaxsr/PanDeck/releases/latest), kalıcı bir klasöre koy ve çift tıkla.

> Windows "bilgisayarınızı korudu" derse **Ek bilgi > Yine de çalıştır** seç. PanDeck ücretli bir Windows imzası taşımadığı için bu uyarı çıkabilir; istersen programı [kaynaktan derleyebilirsin](#derleme). Güvenlik duvarı sorarsa yalnızca **özel ağlara** izin ver.

**2. Cihazını bağla.** Telefon veya tablet bilgisayarla aynı ağda olsun. Bilgisayarda açılan sayfadaki karekodu okut, altı haneli kodu gir.

<p align="center"><img src="docs/gorsel/kod.jpg" alt="Bilgisayarda açılan bağlantı sayfası: karekod ve altı haneli kod" width="720"></p>

**3. Tam ekran yap.** iPhone ve iPad'de Safari'den **Paylaş > Ana Ekrana Ekle** de ve paneli oradan aç. Adres çubuğu kaybolur.

Kod sayfası sonra yine gerekirse saatin yanındaki PanDeck simgesine tıkla. Aynı simgeye sağ tıklayıp **Windows ile başlat**'ı işaretlersen PanDeck bilgisayarla birlikte açılır.

## Kullanım

### Sayfalar

<p align="center"><img src="docs/gorsel/yayin.jpg" alt="Yayın sayfası: sahneler, kayıt süresi, mikrofon ve kamera tuşları" width="860"></p>

Tuşlar sayfalara ayrılır. Sayfa değiştirmek için ekranı yana kaydır ya da alttan sayfanın adını seç. Tuşlar bilgisayardaki durumu da gösterir: açık sahne ve açık mikrofon renklenir, kayıt sürerken tuş kırmızıya döner ve süreyi yazar.

- **Kendiliğinden geçsin:** **Düzenle > Sayfa ayarı > Bu program öne gelince aç** ile sayfayı bir programa bağla.
- **Yerinde kalsın:** Alttaki **Sabitle**, cihazı o sayfada tutar.
- **Sıfırdan başlama:** Müzik, Yayın, Premiere, Photoshop, Discord, Teams, Zoom, Spotify, Tarayıcı, VS Code, Blender, Unity, Micup ve başka programların sayfaları hazır gelir.

### Tuş ekleme ve düzenleme

<p align="center"><img src="docs/gorsel/duzenle.jpg" alt="Düzenleme ekranı: taşınabilen ve boyutu değişen tuşlar" width="860"></p>

Sağ alttaki **Düzenle**'ye dokun. Bilgisayardan yapmak daha rahatsa saatin yanındaki simgeye sağ tıklayıp **Tuşları düzenle** de.

| Yapmak istediğin | Nasıl |
|---|---|
| Tuş veya widget eklemek | **+ Ekle** |
| Tuşun işini, adını, rengini değiştirmek | Tuşa dokun |
| Yerini değiştirmek | Sürükle |
| Boyutunu değiştirmek | Sağ alt köşesinden çek |
| Yeni sayfa açmak | **+ Sayfa** |
| Bir uygulamanın tuşlarını toplu eklemek | **+ Ekle > Uygulama kur** |

Değişiklikler hemen kaydedilir ve bütün cihazlarda görünür. Klasör açmak veya elle kısayol yazmak gibi birkaç iş [ayar dosyasından](docs/ayarlar.md) yapılır.

### Telefonda

<p align="center"><img src="docs/gorsel/telefon.jpg" alt="Telefonda ana sayfa, yayın sayfası ve ses ekranı" width="860"></p>

Aynı tuşlar telefon ekranına göre yeniden dizilir. Birden çok cihaz aynı anda bağlanabilir; tablet yayın sayfasında dururken telefon başka bir sayfada kalabilir.

### Ses ve müzik

<p align="center"><img src="docs/gorsel/ses.jpg" alt="Ses mikseri: görüşme tuşlarının yanında her program için dikey ses çubuğu" width="860"></p>

Alttaki **Sesler**, o sırada ses açmış her program için bir çubuk gösterir. Oyunun sesini kısıp arkadaşının sesini açabilir ya da tek bir programı susturabilirsin. Çubukları **Ses** widget'ı ile sayfana da koyabilirsin; yukarıdaki görüntü hazır **Micup** sayfasıdır.

Şarkı kontrolleri Spotify'da, tarayıcılarda ve Windows medya denetimlerini kullanan oynatıcılarda çalışır.

### OBS'i bağlama

1. OBS'te **Araçlar > WebSocket Sunucu Ayarları**'nı aç.
2. **WebSocket sunucusunu etkinleştir**'i işaretle ve kaydet.

Parolayı yazman gerekmez, PanDeck onu bilgisayardaki OBS ayarından okur. Son anları kaydetme tuşu için OBS'te **Ayarlar > Çıkış** bölümünden Tekrar Oynatma Arabelleği de açık olmalı.

### Ekran düzeni

<p align="center"><img src="docs/gorsel/dizilis.jpg" alt="Ekran düzeni tuşu: iki ekrandaki dört pencerenin yeri" width="560"></p>

Pencerelerini bilgisayarda sevdiğin gibi diz, sonra **Düzenle > + Ekle > Yeni tuş > Ekran düzeni** seçip **Şu anki dizilişi al**'a dokun. Artık tek tuşla hepsi yerine gider, kapalı programlar da açılıp yerleşir. Kaydetmeden önce **Şimdi dene** ile sınayabilirsin.

Yönetici olarak açılmış pencereleri Windows taşıtmaz.

### Dokunmatik fare ve klavye

<p align="center"><img src="docs/gorsel/fare.jpg" alt="Telefonda dokunmatik fare ve bilgisayara gönderme sayfaları" width="860"></p>

Hazır **Fare** sayfasını ekle ya da **Dokunmatik fare** widget'ını istediğin sayfaya koy.

| Hareket | Ne yapar |
|---|---|
| Parmağını kaydır | İmleci oynatır |
| Dokun, çift dokun | Tıklar, çift tıklar |
| İki parmakla dokun | Sağ tıklar |
| İki parmağı sürükle | Sayfayı kaydırır |
| Çift dokunup bırakmadan sürükle | Tutup taşır, yazı seçer |

Alttaki klavye simgesi yazı alanını açar; telefonda yazdığın, bilgisayarda imlecin olduğu yerde çıkar. Yazdıkların kaydedilmez, ama bağlantı şifreli olmadığı için güvenmediğin bir ağda parola yazma. Yönetici olarak açılmış pencerelerde Windows tıklamayı engeller.

### Dosya ve yazı gönderme

<p align="center"><img src="docs/gorsel/gonder.jpg" alt="Bilgisayarda Telefona gönder sayfası, telefonda gelenler listesi" width="860"></p>

**Telefondan bilgisayara:** **Bilgisayara gönder** widget'ında **Fotoğraf** veya **Dosya**'ya dokun. Seçtiklerin **İndirilenler > PanDeck** klasörüne iner. Aynı yerden yazıyı bilgisayarın panosuna koyabilir, bağlantıyı açabilirsin. Gönderme bitene kadar panel açık kalsın; bağlantı kısa süre koparsa kaldığı yerden sürer.

**Bilgisayardan telefona:** Saatin yanındaki simgeye sağ tıklayıp **Telefona gönder** de. Cihazı seç, yazını yaz ya da dosyaları sürükle; ekran görüntüsünü **Ctrl+V** ile yapıştırabilirsin. Telefonda panel açıksa üstte haber çıkar. Öncekiler **Gelenler** düğmesindedir.

| | Bir dosya en çok | Ne kadar durur |
|---|---|---|
| Bilgisayara | 8 GB | Sen silene kadar |
| Telefona | 2 GB | Bir gün ya da PanDeck kapanana kadar |

Program çalıştıran türler (`.exe`, `.bat`, `.lnk` gibi) güvenlik nedeniyle bilgisayara alınmaz.

### Bilgisayar durumu

<p align="center"><img src="docs/gorsel/pc.jpg" alt="Bilgisayar ekranı: sıcaklık, kullanım ve bellek grafikleri" width="860"></p>

Alttaki **Durum** bu ekranı açar. İşlemci veya ekran kartı, seçtiğin sıcaklıkta 10 saniye kalırsa açık olan her panelde uyarı çıkar. İşlemci sıcaklığı her bilgisayarda okunamaz; ekran kartı sıcaklığı yalnızca NVIDIA kartlarda görünür.

### Bilgisayarın masaüstünde

<p align="center"><img src="docs/gorsel/masaustu.jpg" alt="Masaüstündeki widget'lar: saat, hava, şarkı, yapılacaklar, not, geri sayım ve ses" width="860"></p>

Aynı widget'lar bilgisayarın masaüstünde de durabilir; pano geçmişi, geri sayım, son dosyalar ve hızlı başlat yalnızca buradadır. Saatin yanındaki simgeye sağ tıkla, **Masaüstü widget'ları > Yerleştir ve boyutlandır** seç, kutuları yerleştirip **Bitti**'ye bas.

Pencerelerin arkasında dururlar, **Ctrl+Alt+W** hepsini öne getirir. İstemediğini aynı menüden kapatırsın. [Ayrıntılar](docs/ayarlar.md#bilgisayarın-masaüstünde)

### Temalar

<p align="center"><img src="docs/gorsel/temalar.jpg" alt="On üç temanın örnekleri" width="860"></p>

**Düzenle > Görünüm**'de on üç tema, sekiz vurgu rengi, üç tuş biçimi ve üç köşe biçimi var. Seçimin bütün cihazlarda geçerli olur. Paneli bir süre kullanmayınca saati, havayı ve çalan şarkıyı gösteren bekleme ekranını da buradan ayarlarsın.

### Cihazlar ve yedek

<p align="center"><img src="docs/gorsel/yonet.jpg" alt="Cihazlar ve yedek sayfası" width="720"></p>

Saatin yanındaki simgeye sağ tıkla, **Cihazlar ve yedek**'i seç. Bu sayfa yalnızca bilgisayarda açılır.

- **Cihazlar:** Ad ver veya sil. Silinen cihaz yeniden kod girmeden bağlanamaz.
- **Yedek:** Sayfalarını, tuşlarını ve görünümünü tek dosyaya kaydet, başka bilgisayarda yükle. Yüklemeden önce içeriği gösterilir, sonradan geri alabilirsin.

### Güncelleme

PanDeck açılışta ve günde bir kez yeni sürüm var mı diye bakar, varsa saatin yanında haber verir. Sen **Güncelle**'ye basmadan hiçbir şey indirmez. Basınca indirir, kurar ve yeniden açılır; ayarların kalır. Yeni sürüm açılmazsa eskisi kendiliğinden geri gelir.

### Evin dışından kullanma

Bilgisayara ve telefona [Tailscale](https://tailscale.com/download) kur, ikisinde de aynı hesapla giriş yap. PanDeck simgesine tıklayıp **Her yerden** sekmesindeki karekodu okut. Modemde port açma. Bilgisayar açık ve uyanık olmalı.

## Güvenlik

> [!IMPORTANT]
> Bağlantı şifreli değildir (`http`). PanDeck'i evindeki gibi güvendiğin bir ağda kullan. Kafe, okul veya otel ağında simgeye sağ tıklayıp **Çıkış** de; **Duraklat** yeterli değildir.

- **Eşleşme:** Yeni cihaz yalnızca bilgisayarda kod ekranı açıkken eklenir. Beş yanlış denemede kod değişir ve bir dakika beklenir.
- **Ağ:** Yalnızca yerel ağdan ve Tailscale'den gelen bağlantılar kabul edilir. Başka web sitelerinden gelen istekler reddedilir.
- **Yetki:** Eşleşmiş cihaz bilgisayarına tuş gönderebilir. Kaybolan cihazı hemen **Cihazlar ve yedek**'ten sil.
- **Pano:** Cihazlar bilgisayarın panosuna yazı koyabilir ama panoyu okuyamaz. Masaüstündeki pano geçmişi kapalı gelir, diske yazılmaz.
- **Dosyalar:** Eşleşmiş cihaz yalnızca **İndirilenler > PanDeck** klasörüne dosya koyabilir; bilgisayardaki dosyaları okuyamaz, silemez, üstüne yazamaz. Gelen dosya kendiliğinden açılmaz. Cihaz yalnızca **Telefona gönder** sayfasından ona yolladıklarını indirebilir.
- **Güncelleme:** Yalnızca yayımlayanın anahtarıyla imzalanmış dosya kurulur; eski bir sürüm yeni gibi gösterilemez.

**İnternete ne gider?** Yeni sürüm denetimi GitHub'a, hava durumu [Open-Meteo](https://open-meteo.com)'ya bağlanır. Open-Meteo'ya yalnızca aradığın şehir adı ve seçtiğin şehrin konumu gider; hava widget'ı kullanmazsan ve şehir aramazsan bağlanılmaz. Sürüm denetimini simgenin sağ tık menüsünden kapatabilirsin.

## Sorun giderme

| Sorun | Çözüm |
|---|---|
| Sayfa telefonda açılmıyor | İki cihaz aynı ağda olsun, misafir ağı kullanma. Windows Güvenlik Duvarı'nda PanDeck'e özel ağ izni ver. Bilgisayarda VPN varsa kapatıp dene. |
| Dün açılıyordu, bugün açılmıyor | Bilgisayarın adresi değişmiş olabilir. Simgeye tıkla, yeni karekodu okut. |
| Kod kabul edilmiyor | Bilgisayardaki kod sayfası açık kalsın ve o an görünen kodu gir. |
| Kısayol çalışmıyor | Kısayolun gideceği program önde olsun. Yönetici olarak açılmış programlara tuş gönderilemez. |
| OBS tuşları soluk | OBS açık olsun ve [WebSocket](#obsi-bağlama) etkin olsun. Sahne adı OBS'tekiyle aynı olmalı. |
| Mikrofon veya kamera tuşu Micup'ta çalışmıyor | [Micup kısayolları](docs/ayarlar.md#micup) bölümüne bak. |

Başka bir sorun için [kayıt aç](https://github.com/Pandaxsr/PanDeck/issues). `deckpanel.log` dosyası yardımcı olur, ama göndermeden önce içine bak. `config.json` ve özellikle `devices.json` dosyasını paylaşma; ikincisi cihazlarının erişimini taşır.

## Derleme

Gerekenler: Windows, [Rust](https://rustup.rs) (`x86_64-pc-windows-gnu`), Python 3 ve Git Bash.

```bash
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
./derle.sh        # PanDeck.exe üretir
./derle.sh test   # testler
```

| Yol | İçerik |
|---|---|
| `src/` | Sunucu, eşleştirme, tuş işleri ve Windows bağlantıları (Rust) |
| `web/` | Cihazda açılan arayüz; exe'nin içine gömülür |
| `tools/` | Derleme yardımcıları: simge ve sürüm bilgisi, import denetimi |
| `docs/` | Ayar dosyası kılavuzu ve görseller |

Kendi derlemeni dağıtacaksan `src/update.rs` içindeki adresi ve açık anahtarı değiştir.

## Lisans

[MIT](LICENSE). Kullanılan Rust kütüphaneleri kendi lisanslarına tabidir.

PanDeck; OBS, Discord, Micup, Adobe, Spotify ve adı geçen diğer ürünlerden bağımsızdır. Adlar yalnızca uyumluluğu anlatmak içindir. Ekran görüntülerindeki bütün bilgiler örnektir.
