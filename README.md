# Yılbaşı Ağacı (masaüstü widget)

Masaüstünde, duvar kağıdının üstünde ama **bütün uygulama pencerelerinin altında** duran bir
yılbaşı ağacı, bütün ekrana yağan kar, karı küreyen Noel Baba ve yeni yıl geri sayımı.
Windows, Mac ve Linux'ta aynı program çalışır: Rust ile yazıldı, [GPUI](https://gpui.rs) ile
çizilir. Görseller ve yazı tipi programın içine gömülüdür; her sistemde tek bir dosyadır.

- Ağaç ekranın sağ alt köşesinde (kenarlardan 6 piksel) durur ve rüzgârda hafifçe sallanır.
  Işıkları yanıp söner: üç grup sırayla yandığı için ışık dizilerin üzerinde akıyormuş gibi görünür.
  Ağacın altında, karın üstünde hediye paketleri durur.
- Ağacın tepesindeki yıldız resimdekinden büyük çizilir; arkasındaki sıcak ışık yavaşça büyüyüp
  söner ve ağaçla birlikte eğilir.
- Ağacın altında geri sayım kutusu durur: üstte "2027 Yılına", altında "24 Gün 13:12:04 Kaldı",
  en altta beyaz bir zemin üstünde YukaTech logosu ("Tech"in harfleri 18 piksel).
- Bütün masaüstüne kar yağar. Yere düşen kar görev çubuğunun (Mac'te Dock'un) hemen üstünde
  birikir (en fazla 48 piksel). Noel Baba kar küreme aracıyla zeminde soldan sağa geçer: araç
  zıplayıp sallanarak gider, küreğin önünde kar yığılır ve havaya kar fışkırır. Açılıştan
  20 saniye sonra ilk kez gelir, her geçişten 45 saniye sonra yeniden gelir (denemede 2 ve 3 saniye).
- Fare ağacın üzerine gelince imlecin olduğu yerden kar dökülür; fare sallandıkça ağaç daha çok
  sallanır ve daha çok kar dökülür. İmlecin ucunda halkasından asılı bir zil görünür ve sallanır.
- Sadece masaüstünde görünür; açılan pencereler her zaman üstündedir. Görev çubuğunda ve
  Alt+Tab / Cmd+Tab listesinde görünmez, odak çalmaz. Geri sayım kutusu dışında bütün tıklamalar
  alttaki masaüstüne geçer.
- **Kaydırma:** Geri sayım kutusundan tutup sürükleyince ağaç alt hizada sağa sola kayar; imleç
  başka monitöre giderse ağaç o monitörün altına geçer. Bırakılan yer hatırlanır (deneme hariç).
- Sadece **1 Aralık – 8 Ocak 18:00** arasında açılır. 1 Ocak'a kadar geri sayım, sonra
  "Mutlu Yıllar!" gösterir. 8 Ocak 18:00'de kendini kapatır ve kaldırır.
- Yönetici yetkisi gerekmez (kullanıcı bazlı kurulum). Bu sürüm eski sürümlerin (C#, osascript,
  Python) kurulum yerlerini kullanır: üstüne kurulunca eskisini kapatır ve yerine geçer.

## Kullanım

Programa çift tıklayınca **Dene / Kur / Kaldır** diye sorar. Komut satırından sormadan
(Windows'ta `/test` biçimi de olur):

| Komut | Ne yapar |
|---|---|
| `--test` | 15 saniyelik deneme; hiçbir şey kurmaz ya da silmez |
| `--install` | Kurar (ya da günceller) ve ağacı gösterir |
| `--uninstall` | Açık ağacı kapatır ve her şeyi kaldırır |
| `--auto` | Açılışta kullanılır; sezon dışında sessizce kendini kaldırır |

| Sistem | Kur ne yapar |
|---|---|
| Windows | `%LOCALAPPDATA%\YilbasiAgaci\YilbasiAgaci.exe`, açılış: `HKCU\...\CurrentVersion\Run` (`YilbasiAgaci`, `/auto`), konum: `HKCU\Software\YilbasiAgaci` |
| Mac | `~/Library/Application Support/YilbasiAgaci/Yilbasi Agaci.app`, açılış: `~/Library/LaunchAgents/com.yilbasiagaci.tree.plist` |
| Linux | `~/.local/share/yilbasi-agaci/yilbasi-agaci`, açılış: `~/.config/autostart/yilbasi-agaci.desktop` |

Şirket geneli dağıtım (Windows):

- **GPO:** Kullanıcı Yapılandırması → Windows Ayarları → Komut Dosyaları → Oturum Açma:
  `\\sunucu\paylasim\YilbasiAgaci.exe`, parametre `/install`.
- **Intune:** Win32 uygulaması, "User" bağlamında kurulum `YilbasiAgaci.exe /install`,
  kaldırma `YilbasiAgaci.exe /uninstall`.
- **Elle:** Paylaşım bağlantısı ya da ortak klasörle gönderin. E-posta eki olarak gönderilen
  programları Outlook ve Gmail engeller.

İmzasız programları Windows SmartScreen ("Ek bilgi" → "Yine de çalıştır") ve macOS Gatekeeper
(Sistem Ayarları → Gizlilik ve Güvenlik → "Yine de Aç") ilk açılışta durdurabilir. Şirketin kod
imzalama sertifikası varsa Windows'ta `signtool`, Mac'te Developer ID ile imzalayın.

## Mimari

```
src/
  main.rs          komut satırı, sezon, pencereleri açar
  tree.rs          ağaç penceresi: ağaç, ışıklar, yıldız, hediyeler, zil, geri sayım ve logo, sürükleme
  snow.rs          kar penceresi: yağan ve biriken kar, kar küreme aracı
  dialog.rs        Dene / Kur / Kaldır penceresi ve kısa mesajlar
  images.rs        gömülü görseller; sallanan görsellerin açı açı hazırlanması, yıldızın ağaç
                   görselinden kesilmesi
  draw.rs          küçük çizim yardımcıları
  layout.rs        bütün ölçüler ve sabitler
  platform/
    mod.rs         Platform arayüzü (trait): sistemden sisteme değişen her şey
    linux.rs       X11: pencereyi masaüstüne indirme, tıklama geçirme, imleç, kurulum
    windows.rs     Win32: aynısı
    macos.rs       Cocoa: aynısı
assets/            görseller (bell.png ve sign.png: tools/make_images.py üretir; logo.png,
                   sign.png'deki tabelanın kırmızı çerçevesinin içinden kesildi, program
                   sign.png'yi kullanmaz; source/: ağaç görselinin özgün hâli, pakete girmez)
fonts/             DejaVu Sans (her sistemde aynı görünsün diye gömülü)
packaging/         her sistemin başlatıcısı, Info.plist ve BENIOKU.txt dosyaları
patches/xattr/     GPUI'nin bir bağımlılığına tek satırlık Linux düzeltmesi
```

GPUI aynı kodla üç sistemde de çizer, ama bir pencereyi masaüstü seviyesinde tutmayı,
tıklamaları alttaki masaüstüne geçirmeyi, pencereyi taşımayı, imleci ekranın her yerinde okumayı
bilmez; kurulum ve açılışta başlatma da her sistemde farklıdır. Bunların hepsi `Platform`
arayüzünün arkasındadır ve her sistem tek bir dosyadır. Programın geri kalanı hangi sistemde
çalıştığını bilmez. GPUI resimleri döndüremediği için sallanan görseller (zil, kar küreme
aracı) açılışta açı açı bir kez hazırlanır; ağacın sallanması da ince şeritler hâlinde
kaydırılarak çizilir.

## Derleme

GPUI gölgelendiricilerini (shader) her sistemin kendi araçlarıyla derler, bu yüzden her sürüm
kendi sisteminde derlenir. Hepsi `dist/<Sistem>/` klasörünü üretir; `./package.sh` de
`dist/` içindekileri `release/` altında zip'ler (sistem başına bir zip ve hepsini içeren
`YilbasiAgaci.zip`).

| Sistem | Komut | Gerekenler |
|---|---|---|
| Linux | `./build-linux.sh` | Yalnızca Docker (Ubuntu 22.04 imajında derler, 22.04 ve sonrası her masaüstünde çalışır) |
| Windows | `build-windows.cmd` | Rust ([rustup.rs](https://rustup.rs)), Visual Studio Build Tools ve Windows SDK |
| Mac | `./build-macos.sh` | Rust ve Xcode komut satırı araçları; Apple Silicon ve Intel için tek program |

**GitHub Actions:** Proje GitHub'da gizli bir depodadır. `.github/workflows/build.yml` her
`main` gönderiminde (ya da Actions sekmesinden elle) üç sistemi GitHub'ın kendi sanal
makinelerinde derler. Paketleri almak için: Actions → en son "build" çalışması → Artifacts →
`YilbasiAgaci`. İçinde sistem başına bir zip ve hepsini içeren `YilbasiAgaci.zip` vardır.
Bu dosyaları yalnızca depoya erişimi olanlar indirebilir ve GitHub onları 90 gün saklar;
takıma indirip paylaşım bağlantısıyla gönderin.

Linux'ta ölçülen: program 17 MB, bellek ~90 MB, tek çekirdekte işlemci ~%4.
