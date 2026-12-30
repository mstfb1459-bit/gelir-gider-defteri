#![windows_subsystem = "windows"]
//! Gelir Gider Defteri: solda ayın satırları, sağda ayın özeti ya da yeni satır formu.

mod defter;

use corseus_ortak::{
    chrono::{Datelike, NaiveDate},
    depo::{guvenli_yaz, Depo, Is},
    dil::{self, iki, ingilizce},
    egui::{self, pos2, vec2, Align, Align2, Color32, FontId, Id, Key, Layout, Rect, RichText, ScrollArea, Sense, Stroke, Ui, WidgetInfo, WidgetType},
    ikif,
    kabuk::{self, sayi, Bilgi, Kabuk, Uygulama},
    takvim::{self, ay_adi, ay_basi, ay_ekle, bugun},
    tema::{self, ikon, kalin, yazi, Tur},
    ton,
};
use defter::{Defter, Satir};
use std::path::PathBuf;

static BILGI: Bilgi = Bilgi {
    kimlik: "GelirGider",
    ad: ("Gelir Gider Defteri", "Money Notebook"),
    surum: env!("CARGO_PKG_VERSION"),
    simge: include_bytes!(concat!(env!("OUT_DIR"), "/simge64.rgba")),
    takim: [0xF3EDD9, 0xFBF7EA, 0xFFFDF5, 0xEFE8D0, 0xD6CDAF, 0x23302B, 0x66705F, 0x1D7A55, 0x186848, 0x2F9A6E, 0x163F30],
    boy: [1080.0, 720.0],
    en_az: [860.0, 560.0],
    tepsili: false,
    yazilar: &[("defter", "cambriab.ttf")],
};

fn main() {
    kabuk::calistir(&BILGI, |k| {
        let mut d: Depo<Defter> = Depo::ac(k.veri.join("defter.json"));
        if d.onarildi {
            k.soyle(iki("Defter bozulmuştu, son yedekten açıldı.", "The notebook was damaged; the last backup was opened."));
        }
        if d.para.is_empty() {
            d.yaz().para = iki("₺", "$").into();
        }
        let gun = bugun();
        if d.tekrar_gerek(gun) {
            d.yaz().tekrarla(gun);
        }
        Program { ay: ay_basi(gun), gun, form: None, ara: String::new(), sinir: None, geri: None, kayit: None, d }
    });
}

fn serif(b: f32) -> FontId {
    tema::aile("defter", b)
}
fn gelir_rengi() -> Color32 {
    ton::okunur(ton::renk(0x1D7A55), ton::kart(), 4.6)
}
fn gider_rengi() -> Color32 {
    ton::okunur(ton::renk(0xB23A2E), ton::kart(), 4.6)
}
const RENKLER: [u32; 10] = [0xB23A2E, 0xD98B3A, 0x3A7D9D, 0x7A9A3A, 0x8A5A9E, 0xC2688A, 0x4F8F86, 0x9A7348, 0x5B6FB0, 0x7C7C70];

struct Form {
    no: Option<u64>,
    gelir: bool,
    tutar: String,
    tur: String,
    yeni_tur: String,
    not: String,
    gun: NaiveDate,
    tekrar: bool,
    odak: bool,
}

struct Program {
    d: Depo<Defter>,
    ay: NaiveDate,
    gun: NaiveDate,
    form: Option<Form>,
    ara: String,
    sinir: Option<String>,
    geri: Option<Defter>,
    kayit: Option<Is<Option<PathBuf>>>,
}

impl Program {
    fn para(&self, kurus: i64) -> String {
        let s = sayi(kurus as f64 / 100.0, 2);
        if ingilizce() || self.d.para == "$" || self.d.para == "£" {
            format!("{}{}{}", if kurus < 0 { "-" } else { "" }, self.d.para, s.trim_start_matches('-'))
        } else {
            format!("{s} {}", self.d.para)
        }
    }

    fn form_ac(&mut self, s: Option<&Satir>) {
        self.form = Some(match s {
            Some(s) => Form {
                no: Some(s.no),
                gelir: s.gelir,
                tutar: sayi(s.kurus as f64 / 100.0, 2),
                tur: s.tur.clone(),
                yeni_tur: String::new(),
                not: s.not.clone(),
                gun: s.gun,
                tekrar: s.seri.is_some(),
                odak: true,
            },
            None => {
                let b = bugun();
                Form { no: None, gelir: false, tutar: String::new(), tur: String::new(), yeni_tur: String::new(), not: String::new(), gun: if ay_basi(b) == self.ay { b } else { self.ay }, tekrar: false, odak: true }
            }
        });
    }

    fn sol(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        ui.horizontal(|ui| {
            if tema::ikon_dugme(ui, ikon::SOL, iki("Önceki ay", "Previous month"), Tur::Sade, 34.0, false).clicked() {
                self.ay = ay_ekle(self.ay, -1);
            }
            let ad = format!("{} {}", ay_adi(self.ay.month()), self.ay.year());
            ui.label(RichText::new(ad).font(serif(25.0)));
            if tema::ikon_dugme(ui, ikon::SAG, iki("Sonraki ay", "Next month"), Tur::Sade, 34.0, false).clicked() {
                self.ay = ay_ekle(self.ay, 1);
            }
            if self.ay != ay_basi(bugun()) && tema::dugme(ui, "", iki("Bu ay", "This month"), Tur::Yan, 30.0, 0.0).clicked() {
                self.ay = ay_basi(bugun());
            }
        });
        ui.add_space(6.0);
        let en = ui.available_width();
        tema::kutu(ui, Id::new("ara"), &mut self.ara, iki("Bu ayda ara", "Search this month"), en, 40);
        ui.add_space(4.0);
        let ar = defter::kucult(&self.ara);
        let mut l: Vec<Satir> = self.d.ayin(self.ay).filter(|s| ar.is_empty() || defter::kucult(&format!("{} {}", defter::tur_adi(&s.tur), s.not)).contains(&ar)).cloned().collect();
        l.sort_by(|a, b| b.gun.cmp(&a.gun).then(b.no.cmp(&a.no)));
        const SATIR: f32 = 44.0;
        let alan = ui.available_rect_before_wrap();
        // Defter çizgileri liste bitse de sayfa sonuna kadar iner.
        let secili = self.form.as_ref().and_then(|f| f.no);
        let mut tikla = None;
        if l.is_empty() {
            let mut y = alan.top() + SATIR;
            while y < alan.bottom() {
                ui.painter().hline(alan.x_range(), y, Stroke::new(1.0_f32, ton::kenar().gamma_multiply(0.6)));
                y += SATIR;
            }
            let m = if ar.is_empty() { iki("Bu ay daha satır yok.", "No lines this month yet.") } else { iki("Aramana uyan satır yok.", "No line matches your search.") };
            ui.add_space(12.0);
            ui.label(RichText::new(m).font(yazi(15.0)).color(ton::sonuk()));
            return;
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        ScrollArea::vertical().auto_shrink([false; 2]).show_rows(ui, SATIR, l.len().max((alan.height() / SATIR) as usize), |ui, ar| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for i in ar {
                let (q, r) = ui.allocate_exact_size(vec2(ui.available_width(), SATIR), if i < l.len() { Sense::click() } else { Sense::hover() });
                ui.painter().hline(q.x_range(), q.bottom() - 0.5, Stroke::new(1.0_f32, ton::kenar().gamma_multiply(0.6)));
                let Some(s) = l.get(i) else { continue };
                let (ad, para) = (defter::tur_adi(&s.tur), self.para(s.kurus));
                r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, format!("{} {} {}", s.gun.day(), ad, para)));
                if r.hovered() || secili == Some(s.no) {
                    ui.painter().rect_filled(q.shrink2(vec2(0.0, 2.0)), 6.0, ton::kart2());
                }
                let c = q.left_center();
                ui.painter().text(c + vec2(26.0, 0.0), Align2::RIGHT_CENTER, s.gun.day(), serif(16.0), ton::sonuk());
                let renk = if s.gelir { gelir_rengi() } else { gider_rengi() };
                let p = ui.painter().text(q.right_center() - vec2(8.0, 0.0), Align2::RIGHT_CENTER, format!("{}{para}", if s.gelir { "+" } else { "" }), kalin(15.0), renk);
                let kes = ui.painter().with_clip_rect(Rect::from_min_max(q.min, pos2(p.left() - 10.0, q.bottom())));
                let mut m = ad.to_string();
                if s.seri.is_some() {
                    m.push_str("  ↻");
                }
                if s.not.is_empty() {
                    kes.text(c + vec2(40.0, 0.0), Align2::LEFT_CENTER, m, yazi(15.5), ton::yazi());
                } else {
                    kes.text(c + vec2(40.0, -8.0), Align2::LEFT_CENTER, m, yazi(15.0), ton::yazi());
                    kes.text(c + vec2(40.0, 10.0), Align2::LEFT_CENTER, &s.not, yazi(12.5), ton::sonuk());
                }
                if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    tikla = Some(s.clone());
                }
            }
        });
        if let Some(s) = tikla {
            self.form_ac(Some(&s));
        }
        let _ = k;
    }

    fn ozet(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let (gelir, gider) = self.d.toplam(self.ay);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(iki("Bu aydan kalan", "Left this month")).font(yazi(14.0)).color(ton::sonuk()));
                let kalan = gelir - gider;
                ui.label(RichText::new(self.para(kalan)).font(serif(38.0)).color(if kalan < 0 { gider_rengi() } else { ton::yazi() }));
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| k.ayar_dugmesi(ui, 34.0));
        });
        ui.horizontal(|ui| {
            for (ad, n, c) in [(iki("Gelir", "Income"), gelir, gelir_rengi()), (iki("Gider", "Spending"), gider, gider_rengi())] {
                ui.label(RichText::new(ad).font(yazi(14.0)).color(ton::sonuk()));
                ui.label(RichText::new(self.para(n)).font(kalin(15.0)).color(c));
                ui.add_space(12.0);
            }
        });
        if self.d.sinir > 0 {
            ui.add_space(6.0);
            let kal = self.d.sinir - gider;
            kabuk::ilerleme(ui, ui.available_width(), gider as f32 / self.d.sinir as f32);
            let m = if kal >= 0 { ikif!("Harcama sınırına {} kaldı", "{} left before your limit", self.para(kal)) } else { ikif!("Sınırı {} aştın", "{} over your limit", self.para(-kal)) };
            ui.label(RichText::new(m).font(yazi(13.0)).color(if kal < 0 { gider_rengi() } else { ton::sonuk() }));
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if tema::dugme(ui, ikon::EKLE, iki("Yeni satır yaz", "Write a new line"), Tur::Ana, 42.0, 0.0).clicked() {
                self.form_ac(None);
            }
            if tema::dugme(ui, "\u{E8A5}", iki("Tabloya aktar", "Export"), Tur::Yan, 42.0, 0.0).on_hover_text(iki("Bütün defteri Excel'in açtığı bir dosyaya yazar", "Writes the whole notebook to a file Excel can open")).clicked() && self.kayit.is_none() {
                self.kayit = Some(k.kaydet_yeri(iki("Tabloyu kaydet", "Save table"), iki("Gelir gider", "Money"), iki("Tablo dosyası", "Table file"), "csv"));
            }
        });
        ui.add_space(12.0);
        ScrollArea::vertical().id_salt("ozet").auto_shrink([false; 2]).show(ui, |ui| {
            let l = self.d.turler(self.ay);
            if !l.is_empty() {
                ui.label(RichText::new(iki("Para nereye gitti?", "Where did it go?")).font(kalin(15.0)));
                ui.add_space(4.0);
            }
            let en = ui.available_width() - 12.0;
            let ust = l.first().map_or(1, |l| l.1).max(1);
            let g_top = gider.max(1);
            for (ad, n) in &l {
                let (q, r) = ui.allocate_exact_size(vec2(en, 38.0), Sense::hover());
                let adi = defter::tur_adi(ad);
                r.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, format!("{adi}: {}", self.para(*n))));
                let p = ui.painter();
                p.text(q.left_top() + vec2(0.0, 9.0), Align2::LEFT_CENTER, adi, yazi(14.0), ton::yazi());
                p.text(q.right_top() + vec2(0.0, 9.0), Align2::RIGHT_CENTER, ikif!("{}   %{}", "{}   {}%", self.para(*n), (*n * 100 + g_top / 2) / g_top), yazi(13.5), ton::sonuk());
                let cub = Rect::from_min_size(q.min + vec2(0.0, 20.0), vec2(en, 12.0));
                p.rect_filled(cub, 2.0, ton::kart2());
                let o = ui.ctx().animate_value_with_time(Id::new(("cubuk", ad)), *n as f32 / ust as f32, 0.25);
                ui.painter().rect_filled(Rect::from_min_size(cub.min, vec2((en * o).max(3.0), 12.0)), 2.0, ton::renk(RENKLER[defter::sira(ad) % RENKLER.len()]));
            }
            ui.add_space(12.0);
            ui.label(RichText::new(iki("Son altı ay", "Last six months")).font(kalin(15.0)));
            let (q, _) = ui.allocate_exact_size(vec2(en, 150.0), Sense::hover());
            let aylar: Vec<_> = (0..6).map(|i| ay_ekle(self.ay, i - 5)).map(|a| (a, self.d.toplam(a))).collect();
            let ust = aylar.iter().map(|a| a.1 .0.max(a.1 .1)).max().unwrap_or(0).max(1) as f32;
            let taban = q.bottom() - 22.0;
            ui.painter().hline(q.x_range(), taban, Stroke::new(1.0_f32, ton::kenar()));
            let s = en / 6.0;
            for (i, (a, (ge, gi))) in aylar.iter().enumerate() {
                let x = q.left() + s * i as f32;
                let kutu = Rect::from_min_size(pos2(x, q.top()), vec2(s, q.height()));
                let r = ui.interact(kutu, Id::new(("ay", i)), Sense::click());
                r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, format!("{} {}", ay_adi(a.month()), a.year())));
                if r.hovered() {
                    ui.painter().rect_filled(kutu, 5.0, ton::kart2());
                }
                for (j, (n, c)) in [(*ge, ton::renk(0x3E9A72)), (*gi, ton::renk(0xC0564A))].into_iter().enumerate() {
                    let b = ui.ctx().animate_value_with_time(Id::new(("sut", i, j)), n as f32 / ust, 0.25) * (taban - q.top() - 8.0);
                    let gx = (s * 0.27).min(24.0);
                    ui.painter().rect_filled(Rect::from_min_max(pos2(x + s / 2.0 - gx + j as f32 * (gx + 2.0), taban - b), pos2(x + s / 2.0 + j as f32 * (gx + 2.0), taban)), 2.0, c);
                }
                ui.painter().text(pos2(x + s / 2.0, q.bottom() - 10.0), Align2::CENTER_CENTER, takvim::ay_kisa(a.month()), if i == 5 { kalin(13.0) } else { yazi(13.0) }, if i == 5 { ton::yazi() } else { ton::sonuk() });
                if r.on_hover_text(ikif!("Gelir {}\nGider {}", "Income {}\nSpending {}", self.para(*ge), self.para(*gi))).clicked() {
                    self.ay = *a;
                }
            }
        });
    }

    fn form_ciz(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let Some(mut f) = self.form.take() else { return };
        let (mut kapat, mut kaydet, mut sil) = (false, false, false);
        let en = ui.available_width();
        ui.horizontal(|ui| {
            ui.label(RichText::new(if f.no.is_some() { iki("Satırı düzelt", "Edit line") } else { iki("Yeni satır", "New line") }).font(serif(25.0)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| kapat = tema::ikon_dugme(ui, ikon::KAPAT, iki("Vazgeç", "Cancel"), Tur::Sade, 34.0, false).clicked());
        });
        ui.add_space(6.0);
        ScrollArea::vertical().id_salt("form").auto_shrink([false; 2]).max_height(ui.available_height() - 58.0).show(ui, |ui| {
            let en = en - 12.0;
            ui.horizontal(|ui| {
                for (ad, g) in [(iki("Gider", "Spending"), false), (iki("Gelir", "Income"), true)] {
                    if kabuk::cip(ui, ad, f.gelir == g, 36.0).clicked() && f.gelir != g {
                        f.gelir = g;
                        f.tur.clear();
                    }
                }
            });
            ui.add_space(8.0);
            etiket(ui, &ikif!("Tutar ({})", "Amount ({})", self.d.para));
            let r = tema::kutu(ui, Id::new("tutar"), &mut f.tutar, iki("Örnek: 842,50 ya da 120+45", "Example: 842.50 or 120+45"), en, 40);
            if f.odak {
                tema::odakla(ui.ctx(), r.id, &f.tutar);
                f.odak = false;
            }
            kaydet |= r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            ui.add_space(8.0);
            etiket(ui, if f.gelir { iki("Nereden geldi?", "Where from?") } else { iki("Neye gitti?", "Spent on?") });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for t in self.d.tur_listesi(f.gelir) {
                    if kabuk::cip(ui, defter::tur_adi(&t), f.tur == t, 32.0).clicked() {
                        f.tur = t;
                        f.yeni_tur.clear();
                    }
                }
            });
            ui.add_space(6.0);
            if tema::kutu(ui, Id::new("yeni_tur"), &mut f.yeni_tur, iki("ya da kendin yaz", "or type your own"), en, 24).changed() {
                f.tur = f.yeni_tur.trim().to_string();
            }
            ui.add_space(8.0);
            etiket(ui, iki("Gün", "Date"));
            takvim::sec(ui, Id::new("gun"), &mut f.gun, iki("Gün", "Date"), en);
            ui.add_space(8.0);
            etiket(ui, iki("Not (istersen)", "Note (optional)"));
            tema::kutu(ui, Id::new("not"), &mut f.not, iki("Kısa bir not", "A short note"), en, 80);
            kabuk::satir_anahtar(ui, &mut f.tekrar, iki("Her ay tekrarla", "Repeat every month"), iki("Kira, maaş, fatura gibi. Günü gelince kendisi yazılır.", "Rent, salary, bills. It writes itself on the day."));
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            kaydet |= tema::dugme(ui, ikon::KAYDET, iki("Deftere yaz", "Save line"), Tur::Ana, 42.0, 0.0).clicked();
            if f.no.is_some() {
                sil = tema::dugme(ui, ikon::SIL, iki("Satırı sil", "Delete line"), Tur::Yan, 42.0, 0.0).clicked();
            }
        });
        if !k.soru_acik() && ui.input(|i| i.key_pressed(Key::Escape)) {
            kapat = true;
        }
        if sil {
            let no = f.no.unwrap_or(0);
            self.geri = Some(self.d.clone());
            let seri = self.d.yaz().sil(no);
            k.soyle_dugme(if seri { iki("Satır silindi, aylık tekrarı da durdu.", "Line deleted and its repeat stopped.") } else { iki("Satır silindi.", "Line deleted.") }, iki("Geri al", "Undo"), 1);
            return;
        }
        if kaydet {
            match defter::tutar_oku(&f.tutar) {
                None => k.soyle(iki("Tutarı sayı olarak yaz, örnek: 842,50", "Type the amount as a number, for example 842.50")),
                Some(kurus) => {
                    let tur = if f.tur.is_empty() { if f.gelir { "diger_gelir" } else { "diger" }.to_string() } else { f.tur.clone() };
                    self.d.yaz().koy(Satir { no: f.no.unwrap_or(0), gun: f.gun, gelir: f.gelir, kurus, tur, not: f.not.trim().into(), seri: None }, f.tekrar);
                    self.d.yaz().tekrarla(bugun());
                    self.ay = ay_basi(f.gun);
                    k.soyle(iki("Deftere yazıldı.", "Saved."));
                    return;
                }
            }
        }
        if !kapat {
            self.form = Some(f);
        }
    }
}

fn etiket(ui: &mut Ui, m: &str) {
    ui.label(RichText::new(m).font(yazi(13.5)).color(ton::sonuk()));
}

impl Uygulama for Program {
    fn her_kare(&mut self, k: &mut Kabuk) {
        self.d.tik(&k.ctx);
        if let Some(e) = self.d.hata.take() {
            k.soyle(ikif!("Defter kaydedilemedi: {e}", "Could not save: {e}"));
        }
        // Program açıkken gün değişirse aylık satırlar yazılır.
        let g = bugun();
        if g != self.gun {
            if self.ay == ay_basi(self.gun) {
                self.ay = ay_basi(g);
            }
            self.gun = g;
            if self.d.tekrar_gerek(g) {
                self.d.yaz().tekrarla(g);
            }
        }
        k.ctx.request_repaint_after(std::time::Duration::from_secs(60));
        if k.cevap(1) {
            if let Some(g) = self.geri.take() {
                *self.d.yaz() = g;
                k.soyle(iki("Geri geldi.", "Restored."));
            }
        }
        if let Some(Some(y)) = corseus_ortak::depo::bitti(&mut self.kayit, &k.ctx) {
            let (a, o) = dil::tablo_isaretleri();
            match guvenli_yaz(&y, self.d.tablo(&a, &o).as_bytes()) {
                Ok(()) => {
                    corseus_ortak::dosya::goster(&y);
                    k.soyle(iki("Tablo kaydedildi.", "Table saved."));
                }
                Err(e) => k.soyle(ikif!("Kaydedilemedi: {e}", "Could not save: {e}")),
            }
        }
        if !k.soru_acik() && self.form.is_none() && k.ctx.input(|i| i.modifiers.command && i.key_pressed(Key::N)) {
            self.form_ac(None);
        }
    }

    fn ciz(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let t = ui.max_rect();
        ui.painter().rect_filled(t, 0.0, ton::koyu());
        let s = t.shrink(16.0);
        ui.painter().add(egui::epaint::Shadow { offset: vec2(0.0, 6.0), blur: 24.0, spread: 0.0, color: Color32::from_black_alpha(110) }.as_shape(s, 6.0));
        ui.painter().rect_filled(s, 5.0, ton::kart());
        let orta = s.left() + s.width() * 0.52;
        // Cilt gölgesi
        for i in 0..14 {
            let a = (14 - i) as f32 / 14.0;
            for y in [-1.0, 1.0] {
                ui.painter().vline(orta + y * i as f32, s.y_range(), Stroke::new(1.0_f32, Color32::from_black_alpha((26.0 * a * a) as u8)));
            }
        }
        let sol = Rect::from_min_max(s.min, pos2(orta, s.bottom())).shrink2(vec2(24.0, 18.0));
        let sag = Rect::from_min_max(pos2(orta, s.top()), s.max).shrink2(vec2(24.0, 18.0));
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(sol).id_salt("sol"), |ui| self.sol(ui, k));
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(sag).id_salt("sag"), |ui| if self.form.is_some() { self.form_ciz(ui, k) } else { self.ozet(ui, k) });
    }

    fn ayarlar(&mut self, ui: &mut Ui, _: &mut Kabuk) {
        kabuk::baslik(ui, iki("Para birimi", "Currency"));
        ui.horizontal(|ui| {
            for p in ["₺", "$", "€", "£"] {
                if kabuk::cip(ui, p, self.d.para == p, 34.0).clicked() {
                    self.d.yaz().para = p.into();
                }
            }
        });
        kabuk::baslik(ui, iki("Aylık harcama sınırı", "Monthly spending limit"));
        let var = self.d.sinir;
        let s = self.sinir.get_or_insert_with(|| if var > 0 { sayi(var as f64 / 100.0, 2) } else { String::new() });
        if tema::kutu(ui, Id::new("sinir"), s, iki("Boş bırakırsan sınır olmaz", "Leave empty for no limit"), 280.0, 20).changed() {
            self.d.yaz().sinir = defter::tutar_oku(s).unwrap_or(0);
        }
    }

    fn birak(&mut self) {
        self.d.simdi();
    }
}
