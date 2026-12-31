//! Mengambil isi. Salinan rilis tampil lebih dulu, lalu diganti versi terbaru dari GitHub.
//! Jadi perubahan yang disimpan di GitHub tayang tanpa memasang ulang situs.
use leptos::{prelude::*, task::spawn_local};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

use crate::{data::Isi, DASAR};

pub(crate) const REPO: &str = "https://github.com/irsyadskhoeir/irsyads-curriculum";
const MENTAH: &str =
    "https://raw.githubusercontent.com/irsyadskhoeir/irsyads-curriculum/main/content/";

/// `None` bila gagal; `Some(None)` bila berkasnya memang tidak ada.
async fn ambil(alamat: &str) -> Option<Option<String>> {
    let jawaban = JsFuture::from(window().fetch_with_str(alamat)).await.ok()?;
    let jawaban: web_sys::Response = jawaban.dyn_into().ok()?;
    if jawaban.status() == 404 {
        return Some(None);
    }
    if !jawaban.ok() {
        return None;
    }
    JsFuture::from(jawaban.text().ok()?)
        .await
        .ok()?
        .as_string()
        .map(Some)
}

/// Isi berkas di cabang utama GitHub. Salinannya bisa tertinggal sampai lima menit.
pub(crate) async fn terbaru(berkas: &str) -> Option<Option<String>> {
    ambil(&format!("{MENTAH}{berkas}")).await
}

#[derive(Clone, PartialEq)]
pub(crate) enum Muatan<T> {
    Menunggu,
    Ada(T),
    Gagal,
}

pub(crate) fn muat<T: Isi>(berkas: String) -> RwSignal<Muatan<T>> {
    let keadaan = RwSignal::new(Muatan::Menunggu);
    spawn_local(async move {
        let salinan = ambil(&format!("{DASAR}/content/{berkas}"))
            .await
            .flatten()
            .and_then(|t| T::baca(&t).ok());
        if let Some(isi) = &salinan {
            keadaan.try_set(Muatan::Ada(isi.clone()));
        }
        // Pembaca bisa sudah pindah halaman, jadi `try_set`.
        match terbaru(&berkas)
            .await
            .flatten()
            .and_then(|t| T::baca(&t).ok())
        {
            // Isi yang sama tidak digambar ulang supaya ketikan pembaca tidak hilang.
            Some(baru) if salinan.as_ref() != Some(&baru) => {
                keadaan.try_set(Muatan::Ada(baru));
            }
            None if salinan.is_none() => {
                keadaan.try_set(Muatan::Gagal);
            }
            _ => {}
        }
    });
    keadaan
}
