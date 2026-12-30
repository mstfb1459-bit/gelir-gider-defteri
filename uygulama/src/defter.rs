//! Defterin verisi. Para kuruş olarak tam sayı tutulur; yuvarlama hatası olmaz.

use corseus_ortak::{
    chrono::{Datelike, NaiveDate},
    dil::iki,
    takvim::{ay_basi, ay_ekle, kisa},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Satir {
    pub no: u64,
    pub gun: NaiveDate,
    pub gelir: bool,
    pub kurus: i64,
    pub tur: String,
    pub not: String,
    /// Aylık tekrarın numarası.
    pub seri: Option<u64>,
}

/// Her ay aynı gün yazılan satır.
#[derive(Serialize, Deserialize, Clone)]
pub struct Seri {
    no: u64,
    ilk: NaiveDate,
    /// Bugüne kadar yazılan ay sayısı (ilk ay dahil).
    yazilan: i32,
    ornek: Satir,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Defter {
    pub satirlar: Vec<Satir>,
    pub seriler: Vec<Seri>,
    pub para: String,
    pub sinir: i64,
    son: u64,
}

const HAZIR: [(&str, &str, &str, bool); 13] = [
    ("market", "Market", "Groceries", false),
    ("fatura", "Fatura", "Bills", false),
    ("kira", "Kira", "Rent", false),
    ("yemek", "Yemek", "Eating out", false),
    ("ulasim", "Ulaşım", "Transport", false),
    ("saglik", "Sağlık", "Health", false),
    ("giyim", "Giyim", "Clothes", false),
    ("eglence", "Eğlence", "Fun", false),
    ("diger", "Diğer", "Other", false),
    ("maas", "Maaş", "Salary", true),
    ("ek_is", "Ek iş", "Side job", true),
    ("harclik", "Harçlık", "Allowance", true),
    ("diger_gelir", "Diğer gelir", "Other income", true),
];
/// Hazır türler dile göre yazılır; kullanıcının yazdığı tür olduğu gibi kalır.
pub fn tur_adi(t: &str) -> &str {
    HAZIR.iter().find(|h| h.0 == t).map_or(t, |h| iki(h.1, h.2))
}
/// Türün hep aynı renkte görünmesi için sabit sıra.
pub fn sira(t: &str) -> usize {
    HAZIR.iter().position(|h| h.0 == t).unwrap_or_else(|| t.bytes().fold(7usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize)))
}
pub fn kucult(s: &str) -> String {
    s.trim().replace('İ', "i").replace('I', "ı").to_lowercase().replace('ı', "i")
}

/// "1.250,50", "1,250.50", "842", "120+45,5" → kuruş.
pub fn tutar_oku(s: &str) -> Option<i64> {
    let mut top = 0i64;
    for p in s.split('+') {
        let p: String = p.chars().filter(|c| !c.is_whitespace() && !"₺$€£".contains(*c)).collect();
        if p.is_empty() || !p.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
            return None;
        }
        // Son ayırıcıdan sonra 1-2 hane varsa kuruştur; 3 hane varsa binlik ayırıcıdır.
        let (tam, kes) = match p.rfind(['.', ',']) {
            Some(i) if p.len() - i - 1 <= 2 => (&p[..i], &p[i + 1..]),
            _ => (&p[..], ""),
        };
        let tam: String = tam.chars().filter(char::is_ascii_digit).collect();
        if tam.is_empty() && kes.is_empty() {
            return None;
        }
        let t: i64 = if tam.is_empty() { 0 } else { tam.parse().ok()? };
        let k: i64 = format!("{kes:0<2}").parse().ok()?;
        top = top.checked_add(t.checked_mul(100)?.checked_add(k)?)?;
    }
    (top > 0 && top < 1_000_000_000_000_00).then_some(top)
}

impl Defter {
    pub fn ayin(&self, ay: NaiveDate) -> impl Iterator<Item = &Satir> {
        self.satirlar.iter().filter(move |s| s.gun.year() == ay.year() && s.gun.month() == ay.month())
    }
    pub fn toplam(&self, ay: NaiveDate) -> (i64, i64) {
        self.ayin(ay).fold((0, 0), |t, s| if s.gelir { (t.0 + s.kurus, t.1) } else { (t.0, t.1 + s.kurus) })
    }
    /// Ayın giderleri türe göre, büyükten küçüğe.
    pub fn turler(&self, ay: NaiveDate) -> Vec<(String, i64)> {
        let mut l: Vec<(String, i64)> = Vec::new();
        for s in self.ayin(ay).filter(|s| !s.gelir) {
            match l.iter_mut().find(|t| t.0 == s.tur) {
                Some(t) => t.1 += s.kurus,
                None => l.push((s.tur.clone(), s.kurus)),
            }
        }
        l.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        l
    }
    /// Hazır türler ve kullanıcının daha önce yazdıkları.
    pub fn tur_listesi(&self, gelir: bool) -> Vec<String> {
        let mut l: Vec<String> = HAZIR.iter().filter(|h| h.3 == gelir).map(|h| h.0.to_string()).collect();
        for s in self.satirlar.iter().rev().filter(|s| s.gelir == gelir) {
            if l.len() < 24 && !l.contains(&s.tur) {
                l.push(s.tur.clone());
            }
        }
        l
    }
    fn yeni_no(&mut self) -> u64 {
        self.son = self.son.max(self.satirlar.iter().map(|s| s.no).max().unwrap_or(0)) + 1;
        self.son
    }
    /// Yeni satır yazar ya da aynı numaralı satırı değiştirir.
    pub fn koy(&mut self, mut s: Satir, tekrar: bool) {
        let eski = self.satirlar.iter().position(|x| x.no == s.no && s.no != 0);
        s.seri = eski.and_then(|i| self.satirlar[i].seri);
        if !tekrar {
            if let Some(n) = s.seri.take() {
                self.seri_birak(n);
            }
        }
        if eski.is_none() {
            s.no = self.yeni_no();
        }
        if tekrar {
            match s.seri.and_then(|n| self.seriler.iter_mut().find(|x| x.no == n)) {
                Some(x) => {
                    // Gün değiştiyse sonraki aylar yeni günden sayılır.
                    if s.gun.day() != x.ornek.gun.day() {
                        x.ilk = s.gun;
                        x.yazilan = 1;
                    }
                    x.ornek = s.clone();
                }
                None => {
                    let n = self.yeni_no();
                    s.seri = Some(n);
                    self.seriler.push(Seri { no: n, ilk: s.gun, yazilan: 1, ornek: s.clone() });
                }
            }
        }
        match self.satirlar.iter_mut().find(|x| x.no == s.no) {
            Some(x) => *x = s,
            None => self.satirlar.push(s),
        }
    }
    fn seri_birak(&mut self, n: u64) {
        self.seriler.retain(|x| x.no != n);
        self.satirlar.iter_mut().filter(|x| x.seri == Some(n)).for_each(|x| x.seri = None);
    }
    /// Satırı siler; aylık tekrarı varsa durdurur ve `true` döner.
    pub fn sil(&mut self, no: u64) -> bool {
        let Some(i) = self.satirlar.iter().position(|s| s.no == no) else { return false };
        let seri = self.satirlar.remove(i).seri;
        if let Some(n) = seri {
            self.seri_birak(n);
        }
        seri.is_some()
    }
    pub fn tekrar_gerek(&self, bugun: NaiveDate) -> bool {
        self.seriler.iter().any(|x| ay_ekle(x.ilk, x.yazilan) <= bugun)
    }
    /// Günü gelen aylık satırları yazar.
    pub fn tekrarla(&mut self, bugun: NaiveDate) {
        for i in 0..self.seriler.len() {
            loop {
                let x = &self.seriler[i];
                let gun = ay_ekle(x.ilk, x.yazilan);
                if gun > bugun {
                    break;
                }
                let (n, mut s) = (x.no, x.ornek.clone());
                self.seriler[i].yazilan += 1;
                // O ayda aynı serinin satırı zaten varsa (kullanıcı günü değiştirmiş) ikinci kez yazılmaz.
                if self.satirlar.iter().any(|y| y.seri == Some(n) && ay_basi(y.gun) == ay_basi(gun)) {
                    continue;
                }
                s.no = self.yeni_no();
                s.gun = gun;
                s.seri = Some(n);
                self.satirlar.push(s);
            }
        }
    }
    /// Excel'in açtığı tablo (UTF-8, işaretli).
    pub fn tablo(&self, ayir: &str, ondalik: &str) -> String {
        let hucre = |s: &str| {
            // Formül sanılmasın diye başına kesme konur.
            let s = if s.starts_with(['=', '+', '-', '@']) { format!("'{s}") } else { s.to_string() };
            if s.contains(ayir) || s.contains(['"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s }
        };
        let mut l: Vec<&Satir> = self.satirlar.iter().collect();
        l.sort_by_key(|s| (s.gun, s.no));
        let mut c = String::from("\u{FEFF}");
        c.push_str(&[iki("Gün", "Date"), iki("Tür", "Type"), iki("Kalem", "Category"), iki("Not", "Note"), iki("Tutar", "Amount")].join(ayir));
        for s in l {
            let t = format!("{}{}{ondalik}{:02}", if s.gelir { "" } else { "-" }, s.kurus / 100, s.kurus % 100);
            c.push_str("\r\n");
            c.push_str(&[kisa(s.gun).as_str(), if s.gelir { iki("Gelir", "Income") } else { iki("Gider", "Spending") }, &hucre(tur_adi(&s.tur)), &hucre(&s.not), &t].join(ayir));
        }
        c.push_str("\r\n");
        c
    }
}

#[cfg(test)]
mod dene {
    use super::*;
    fn g(y: i32, a: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, a, d).unwrap()
    }
    fn s(gun: NaiveDate) -> Satir {
        Satir { no: 0, gun, gelir: false, kurus: 100, tur: "kira".into(), not: "=1".into(), seri: None }
    }
    #[test]
    fn tutar() {
        for (m, n) in [("842,50", 84250), ("1.250,50", 125050), ("1,250.5", 125050), ("1.250", 125000), ("120+45,5", 16550), ("0,05", 5), ("1.234.567", 123456700), (" 12 ₺", 1200)] {
            assert_eq!(tutar_oku(m), Some(n), "{m}");
        }
        for m in ["", "abc", "-5", "0", "5+", ",", "99999999999999999999"] {
            assert_eq!(tutar_oku(m), None, "{m}");
        }
    }
    #[test]
    fn tekrar() {
        let mut d = Defter::default();
        d.koy(s(g(2026, 1, 31)), true);
        d.tekrarla(g(2026, 4, 30));
        let mut l: Vec<_> = d.satirlar.iter().map(|x| x.gun).collect();
        l.sort();
        assert_eq!(l, [g(2026, 1, 31), g(2026, 2, 28), g(2026, 3, 31), g(2026, 4, 30)]);
        d.tekrarla(g(2026, 4, 30));
        assert_eq!(d.satirlar.len(), 4);
        // Günü değişince aynı aya ikinci satır yazılmaz.
        let mut x = d.satirlar[1].clone();
        x.gun = g(2026, 2, 10);
        d.koy(x, true);
        d.tekrarla(g(2026, 5, 9));
        assert_eq!(d.satirlar.len(), 4);
        d.tekrarla(g(2026, 5, 10));
        assert_eq!(d.satirlar.len(), 5);
        assert!(d.sil(d.satirlar[0].no));
        d.tekrarla(g(2027, 5, 10));
        assert_eq!(d.satirlar.len(), 4);
        assert!(d.tablo(";", ",").contains("'=1;-1,00"));
    }
}
