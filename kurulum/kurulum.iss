; Gelir Gider Defteri kurulum programı: ISCC /DKaynak=<release klasörü> kurulum.iss
#define Ad "Gelir Gider Defteri"
#define Kimlik "4A519D82-70A8-5D2C-B48D-D35D0DD3F03A"
#define Exe "GelirGider.exe"
#ifndef Kaynak
  #define Kaynak SourcePath + "..\target\release"
#endif
#define Surum GetStringFileInfo(Kaynak + "\" + Exe, "ProductVersion")
#define Site "https://github.com/mstfb1459-bit/gelir-gider-defteri"
#ifndef Cikti
  #define Cikti SourcePath + "..\indir"
#endif
#define CiktiAdi "GelirGider-Setup"
#define Simge SourcePath + "logo.ico"
#define Resim SourcePath + "logo.png"
#define YanResim SourcePath + "yan.png"
#define Kilit "Local\Corseus.GelirGider"
#define Veri "{localappdata}\Corseus\GelirGider"

#include "sablon.iss"

[Files]
Source: "{#Kaynak}\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
