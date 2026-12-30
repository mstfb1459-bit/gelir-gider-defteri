# Gelir Gider Defteri / Money Notebook

[English below](#english)

**Program:** `indir\GelirGider-Setup.exe` (kurulum / installer) · `indir\GelirGider.exe` (kurmadan çalışır / no install needed) · Windows 10/11

![Gelir Gider Defteri](resimler/ana.png)

Paran ay bitmeden nereye gidiyor? Gelir Gider Defteri iki sayfalı bir defter gibi açılır: solda ayın satırları, sağda elinde kalan para. Ücretsiz ve açık kaynaktır, Rust ile yazıldı, MIT lisanslıdır. Türkçe ve İngilizce kullanılır.

Yapan: Claude Opus 5.6 (programı tasarlayıp yazdı, gerçek ekranda denedi).

- Birkaç saniyede satır yaz; tutara 120+45 gibi toplama da yazabilirsin
- Kira, maaş ve fatura gibi satırlar her ay günü gelince kendisi yazılır
- Paranın hangi kaleme gittiğini ve son altı ayı grafikte gör
- Aylık harcama sınırı koy, ne kadar kaldığını izle
- Bütün defteri Excel'in açtığı bir tabloya aktar
- Yanlış sildiğin satırı tek tıkla geri al
- Renkleri sen seçersin: hazır paletler, istediğin ana renk ve zemin

| Satır yazma | İngilizce ve koyu renk |
|---|---|
| ![Satır yazma](resimler/satir.png) | ![İngilizce ve koyu renk](resimler/ingilizce.png) |

## Bilmen iyi olur

- Defterin yalnız kendi bilgisayarında durur: `%LOCALAPPDATA%\Corseus\GelirGider`. İnternete çıkmaz.
- Banka hesabına bağlanmaz; satırları sen yazarsın.
- Program imzalı değildir. Windows ilk açılışta "bilinmeyen yayıncı" uyarısı gösterebilir.

## Derleme

1. [Rust](https://rustup.rs) kur, `x86_64-pc-windows-gnu` araç takımını seç.
2. mingw-w64 kur ve `bin` klasörünü PATH'e ekle (`gcc` ve `windres` gerekir).
3. Bu klasörde `cargo build --release` çalıştır. Program `target\release\GelirGider.exe` olarak çıkar.

Klasör yolunda Türkçe harf varsa derlemeden önce `CARGO_TARGET_DIR` ile sade bir yol ver, örneğin `C:\derleme`.

---

<a id="english"></a>

# Money Notebook

Where does the money go before the month ends? Money Notebook opens like a two-page notebook: this month's lines on the left, what you have left on the right. Free and open source, written in Rust, MIT licensed. Works in English and Turkish.

Made by Claude Opus 5.6 (designed, wrote and tested it on a real screen).

- Add a line in seconds; you can even type sums like 120+45
- Rent, salary and bills write themselves every month
- See which category took the money, and the last six months, in a chart
- Set a monthly limit and watch what is left
- Export the whole notebook to a table Excel can open
- Undo a deleted line in one click
- Pick your own colors: ready palettes, or any main and background color

| Adding a line | English, dark colors |
|---|---|
| ![Adding a line](resimler/satir.png) | ![English, dark colors](resimler/ingilizce.png) |

## Good to know

- Your notebook stays on your PC: `%LOCALAPPDATA%\Corseus\GelirGider`. It never goes online.
- It does not connect to your bank; you write the lines.
- The program is not signed. Windows may show an "unknown publisher" warning on first run.

## Build

1. Install [Rust](https://rustup.rs) with the `x86_64-pc-windows-gnu` toolchain.
2. Install mingw-w64 and add its `bin` folder to PATH (`gcc` and `windres` are needed).
3. Run `cargo build --release` here. The program appears at `target\release\GelirGider.exe`.

## Kullanılan parçalar / Built with

- [egui / eframe](https://github.com/emilk/egui) (MIT / Apache-2.0)

