//! Corseus masaüstü uygulamalarının ortak parçaları: labirent küp simgesi,
//! seçilebilir renkler, düğmeler, açılış/kapanış, Windows tepsisi, ses ve pencere işleri.
pub mod depo;
pub mod dil;
pub mod dosya;
pub mod kabuk;
pub mod kup;
#[cfg(feature = "resim")]
pub mod resim;
pub mod ses;
pub mod takvim;
pub mod tema;
pub mod tepsi;
pub mod ton;
pub mod win;
pub mod yazdir;

pub use chrono;
pub use eframe;
pub use eframe::egui;