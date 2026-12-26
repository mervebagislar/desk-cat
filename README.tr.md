# Desk Cat 🐾

🇹🇷 Türkçe · [🇬🇧 English](README.md)

Masaüstünde yaşayan gerçek bir yavru kedi. Ekranının köşesinde gözleri açık kıvrılıp yatar ve nefes alır; arada kalkıp patisini yalar, miyavlar, gezinir, uyuklar. Sen çalışırken yanında durur. Odak süresini tutar, istersen tarayıcını kapatır, iş dosyanı açıp ekrana çekerek getirir.

**macOS** ve **Windows**'ta çalışır.

![Desk Cat: oturuyor, yürüyor, oynuyor, yatıyor, uyuyor](docs/poses.png)

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/panel.png" width="200" alt="Kediye tıklayınca açılan panel"><br><sub>Kediye tıklayınca açılan panel</sub></td>
    <td align="center"><img src="docs/screenshots/focus.png" width="200" alt="Odak sayacı"><br><sub>Odak süresi</sub></td>
    <td align="center"><img src="docs/screenshots/pet.png" width="200" alt="Sevilen kedi"><br><sub>Sev</sub></td>
    <td align="center"><img src="docs/screenshots/sleep.png" width="200" alt="Uyuyan kedi"><br><sub>Uyu</sub></td>
  </tr>
</table>

## İndir

Son sürüm **[Releases](../../releases/latest)** sayfasında:

| Sistem | Dosya |
|---|---|
| macOS (Apple Silicon: M1 ve sonrası) | `Desk-Cat-…-mac.dmg` |
| Windows 10 / 11 (64 bit) | `Desk-Cat-…-windows-setup.exe` (ya da `.msi`) |

### macOS'ta kurulum

1. `.dmg` dosyasını aç, **Desk Cat**'i **Uygulamalar** klasörüne sürükle.
2. İlk açılışta macOS "geliştirici doğrulanamadı" diyebilir: **Sistem Ayarları → Gizlilik ve Güvenlik**'te en altta **Yine de Aç**'a bas.
3. Kedi ekranın sağ altında belirir, menüsü üst menü çubuğundaki kedi simgesindedir.
4. **Dosya getir** ve **Tarayıcıyı kapat** başka uygulamaların pencerelerine dokunduğu için bir kez izin ister: **Sistem Ayarları → Gizlilik ve Güvenlik → Erişilebilirlik → Desk Cat**'i aç.

### Windows'ta kurulum

1. `…-windows-setup.exe` dosyasını çalıştır. Yönetici izni istemez.
2. Kurulum dosyası imzasız olduğu için Windows **"Windows bilgisayarınızı korudu"** uyarısı gösterir. Metnin altındaki küçük **Ek bilgi** yazısına, sonra **Yine de çalıştır**'a bas.
   - Hiç açılmıyorsa dosyaya sağ tıkla → **Özellikler** → en altta **Engellemeyi kaldır** → **Tamam**, sonra yeniden çalıştır.
3. Kedi görev çubuğunun üstünde, sağ altta belirir. Menüsü saatin yanındaki simgelerdedir (gizli simgeler okunun **^** içinde olabilir).

## Neler yapıyor

Kediye tıklayınca miyavlar ve bir panel açılır. Aynı seçenekler menü çubuğundaki (Windows'ta saatin yanındaki) simgede de var.

| | |
|---|---|
| **Sev** | Kedi doğrulup oturur, etrafa bakar, mırlar, kalpler uçuşur. Fareyle kedinin üstünde gezinerek de sevebilirsin. |
| **Oyna** | Arka ayaklarının üstünde doğrulup patisiyle havayı tokatlar, sonra öne atlar. |
| **Yürü** | Doğrulup ekranın altında uzunca gezinir, kenara gelince döner, sonra kedilerin oturduğu gibi oturur ve yine yatar. |
| **Uyu** | "Uyuyacağım, rahatsız etme beni" der, esneyip kıvrılır, gözlerini kapatır. Üstüne tıklayınca uyanır. |
| **Tarayıcıyı kapat** | Öndeki tarayıcı penceresinin tepesine çıkar, kapatma düğmesine yürür (Mac'te sol üstteki kırmızı düğme, Windows'ta sağ üstteki ✕), patisiyle basar ve geri döner. |
| **Dosya getir** | Hangi dosyayı (ya da menüden **Klasör getir…** ile klasörü) istediğini sorar, açar ve penceresini ekranın sağ kenarından ortaya çekerek getirir. Dosyayı kedinin üstüne sürükleyip bırakırsan doğrudan onu getirir. |
| **Odaklan** | Süreyi kendin ayarla: **−** / **+** ile 5'er dakika ya da kutuya yazarak (1–240 dk), sonra **Başlat**. Son seçtiğin süreyi hatırlar. Odak boyunca kedi sakince yatar; süre bitince zil çalar, miyavlar ve sevinir. **5 dk mola** da var. |
| **İsim** | Panelin başlığındaki **✎** ile kediye isim ver. |

Boştayken gözleri açık, kıvrılmış yatar ve nefes alır. Kendi kendine de arada kalkıp patisini yalar, miyavlar, kısa bir tur atar ve uyuklar.

**Menüdeki diğer seçenekler:** 25 / 50 dk odak, durdur, *Odak başlarken tarayıcıyı kapat*, boyut (küçük / orta / büyük), sesi aç / kapat, kediyi gizle / göster, köşeye geri koy, çık.

**Kediyi taşımak için** sürükle. Kedinin dışındaki her yere yapılan tıklama arkadaki pencereye geçer, yani hiçbir şeyi engellemez.

### Güvenlik notları

- Kedi tarayıcıyı **kendiliğinden asla kapatmaz**; yalnızca sen istediğinde ya da *Odak başlarken tarayıcıyı kapat* işaretliyse odak başlarken kapatır. Kapatırken pencerenin kendi kapatma düğmesine basar, yani tarayıcı açık sekmeler için soru sorabilir ve onları bir dahaki sefere geri getirir.
- **Dosya getir** belgeleri ve klasörleri açar; programları ve betikleri (`.exe`, `.app`, `.sh`, `.bat`, `.ps1` …) **asla açmaz**.

## Geliştirme

[Tauri 2](https://tauri.app) ile yapıldı: ayrı bir tarayıcı paketlemek yerine sistemin web görünümünü kullanır, bu yüzden uygulama küçüktür.

| Yol | Ne |
|---|---|
| `src/` | Penceredeki sayfa: `index.html`, `style.css`, `main.js`; kedi klipleri `src/clips/`, miyav sesleri `src/sounds/` |
| `src-tauri/` | Rust tarafı: pencere yerleşimi, tıklamaların arkaya geçmesi, menü, tarayıcıyı bulup kapatma (`browser.rs`), pencere çekme (`grab.rs`) |
| `assets/source/`, `assets/ai/` | Kaynakların listesi ve lisansları (`assets/source/SOURCES.md`), yapay zekâyla üretilen videolar. Ham Pixabay videoları lisans gereği depoda yok; klipleri yeniden üretmek için `SOURCES.md`'deki bağlantılardan indir. |
| `scripts/build-clips.sh` | Yeşil ekranı temizleyip şeffaf klipleri üretir (ffmpeg gerekir) |
| `scripts/mac-install.sh` | Mac uygulamasını sabit bir sertifikayla imzalar, kurar ve `.dmg`'yi hazırlar |

```bash
npm install
npm run dev                      # yerelde çalıştır
npx tauri build --bundles app    # Mac uygulamasını derle
./scripts/mac-install.sh         # imzala, /Applications'a kur, dist-mac/ içine .dmg yap
```

- **Windows kurulumları** Windows bilgisayar olmadan da derlenir: GitHub'da **Actions → Windows build → Run workflow** (ya da `v*` etiketi gönder). `.exe` ve `.msi` çalışmanın sonunda indirilebilir.
- **Mac imzası neden önemli:** imzasız (ad-hoc) derlemelerin parmak izi her derlemede değişir ve macOS Erişilebilirlik iznini unutur. `mac-install.sh` uygulamayı her seferinde aynı sertifikayla imzalar, böylece izin güncellemelerden sonra da kalır. Başka bir sertifika için `DESKCAT_IDENTITY` ortam değişkenini ver.
- **Klipler:** `scripts/build-clips.sh` her klibin iki sürümünü üretir: Windows için `.webm` (VP9 + alfa), macOS için `.mov` (HEVC + alfa, yalnızca Mac'te üretilebilir). Hangi saniyelerin kullanılacağı betiğin başındaki `CLIPS` tablosunda.
- **Sayfayı tarayıcıda önizle:** `src/` klasörünü sun ve Chromium tabanlı bir tarayıcıda `http://localhost:PORT/?webm` aç.
- **Elle tıklamadan dene:** `DESKCAT_DEMO=walk,sleep,perch_test` bu menü eylemlerini açılışta sırayla çalıştırır ve günlüğü terminale yazar (`perch_test`: tarayıcının kapatma düğmesine yürür ama basmaz). macOS'ta tarayıcı kapatma denemeleri `~/Library/Logs/Desk Cat/desk-cat.log` dosyasına yazılır.

## Kaynaklar

- Kedi: bir kedinin referans fotoğrafından yapay zekâyla üretilmiş yeşil ekran videoları (oturma, yürüme, yalanma, yatma, oyun, uyku; Higgsfield). Yeşil ekran `scripts/build-clips.sh` ile temizlenir. Videolar `assets/ai/` içinde.
- Miyav sesi: önceki yapay zekâ yürüme videosundan alındı. İlk sürümde kullanılan Pixabay videolarının kaynakları `assets/source/SOURCES.md`'de duruyor, artık kullanılmıyorlar.

---

### In English

Desk Cat is a real kitten that lives on your macOS or Windows desktop. It lies curled up with its eyes open and breathing, washes a paw, meows, strolls and naps now and then. It times your focus sessions with a length you choose and meows when time is up. On request it walks to your browser's close button and presses it, and it fetches a work file by pulling its window in from the screen edge. Downloads are on the **Releases** page. The Windows installer is unsigned: choose *More info → Run anyway*. On macOS, allow *Desk Cat* under *Privacy & Security → Accessibility* for fetching and closing windows. The app's interface is in Turkish.
