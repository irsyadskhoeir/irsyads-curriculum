//! Jurnal dan buku kerja staf. Data privat hanya berada di memori halaman dan server.
use crate::{
    api::{self, param, teks, Sinyal},
    tim::{gerbang, pesan, toolbar},
    visual::ikon,
    Halaman,
};
use leptos::{ev, prelude::*, task::spawn_local};
use serde_json::{json, Value};
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::BroadcastChannel;
mod editor;
mod riwayat;

const JURNAL: &str = "/kurikulum/jurnal/";
const BUKU: &str = "/kurikulum/buku-kerja/";
const HASIL: &str = "/kurikulum/ajuan/?id={id}";
const KANAL: &str = "ruang-icn-periksa-sesi";

/// Pemberitahuan kosong. Identitas dan token tidak pernah dibagikan antartab.
pub(crate) fn perubahan_sesi() {
    if let Ok(kanal) = BroadcastChannel::new(KANAL) {
        let _ = kanal.post_message(&wasm_bindgen::JsValue::NULL);
        kanal.close();
    }
}

pub(crate) fn tujuan(jenis: &str) -> Option<&'static str> {
    match jenis {
        "jurnal" => Some(JURNAL),
        "perangkat" | "hasil-ajar" | "evaluasi-diri" => Some(BUKU),
        _ => None,
    }
}
pub fn kembali(kunci: &str) -> impl IntoView {
    tujuan(kunci).map(|url|view!{
        <a class="balik" href=url>{ikon("left")}{if url==JURNAL{"Jurnal mengajar"}else{"Buku kerja"}}</a>
    })
}
pub fn halaman() -> AnyView {
    gerbang(ruang)
}

#[derive(Clone, Default)]
struct Filter {
    cari: String,
    bulan: String,
    tahap: String,
    semua: bool,
    halaman: Vec<i64>,
}
impl Filter {
    fn permintaan(&self, jurnal: bool) -> Value {
        json!({"aksi":"daftar","ruang":if jurnal{"jurnal"}else{"buku"},
        "cari":self.cari,"bulan":self.bulan,"tahap":self.tahap,"semua":self.semua,
        "sebelum":self.halaman.last().copied().unwrap_or_default()})
    }
}
fn ruang() -> AnyView {
    let jurnal =
        Halaman::dari(&window().location().pathname().unwrap_or_default()) == Halaman::Jurnal;
    let data = RwSignal::new(Value::Null);
    let filter = RwSignal::new(Filter::default());
    let sesi = expect_context::<Sinyal>();
    let urut = RwSignal::new(0u64);
    let terkunci = RwSignal::new(false);
    let tutup = move || {
        terkunci.try_set(true);
        data.try_set(Value::Null);
    };
    let pergi = window_event_listener(ev::pagehide, move |_| tutup());
    on_cleanup(move || pergi.remove());
    let cek = move || {
        let Some(Some(token)) = sesi.try_with_untracked(|s| s["csrf"].as_str().map(str::to_owned))
        else {
            return;
        };
        spawn_local(async move {
            if !matches!(api::kirim("api/session",None,"").await,Ok(v) if v["csrf"]==token) {
                tutup();
            }
        });
    };
    let fokus = window_event_listener(ev::focus, move |_| cek());
    on_cleanup(move || fokus.remove());
    // Selalu validasi terhadap server, termasuk saat tab tersembunyi.
    if let Ok(kanal) = BroadcastChannel::new(KANAL) {
        let periksa = Closure::<dyn FnMut()>::new(cek);
        kanal.set_onmessage(Some(periksa.as_ref().unchecked_ref()));
        let langganan = StoredValue::new_local((kanal, periksa));
        on_cleanup(move || {
            langganan.try_with_value(|(kanal, _)| {
                kanal.set_onmessage(None);
                kanal.close();
            });
        });
    }
    if let Ok(timer) = set_interval_with_handle(cek, std::time::Duration::from_secs(60)) {
        on_cleanup(move || timer.clear());
    }
    Effect::new(move |_| {
        let body = filter.with(|f| f.permintaan(jurnal));
        if terkunci.get() {
            return;
        }
        let no = urut.get_untracked() + 1;
        urut.set(no);
        data.set(Value::Null);
        let token = sesi.with_untracked(|s| teks(&s["csrf"]));
        spawn_local(async move {
            let hasil = api::kirim("api/guru", Some(body), &token)
                .await
                .unwrap_or_else(|e| json!({"error":e}));
            if urut.try_get_untracked() == Some(no) && terkunci.try_get_untracked() == Some(false) {
                data.try_set(hasil);
            }
        });
    });
    let awal = if jurnal { JURNAL } else { BUKU };
    let judul = if jurnal {
        "Jurnal mengajar"
    } else {
        "Buku kerja guru"
    };
    view!{
        <div class="gr">
            {move || (!terkunci.get()).then(toolbar)}
            <section class="gr-sampul">
                <div><span>{ikon("lock")}"Ruang guru · MA ICN"</span>
                    <h1>{judul}</h1>
                    <p>{if jurnal{"Catat kegiatan kelas dan tindak lanjut pada hari mengajar."}else{"Siapkan perangkat ajar, laporan pembelajaran, dan evaluasi diri."}}</p>
                </div>
                <img alt="" width="152" height="124" src="/kurikulum/seni/book.svg"/>
            </section>
            <div role="navigation" class="gr-nav" aria-label="Ruang guru">
                <a href=JURNAL aria-current=jurnal.then_some("page")>"Jurnal mengajar"</a>
                <a href=BUKU aria-current=(!jurnal).then_some("page")>"Buku kerja"</a>
                <a href=if jurnal{"/kurikulum/sop/sop-kur-06/"}else{"/kurikulum/sop/sop-kur-02/"}>"Baca SOP"{ikon("up")}</a>
            </div>
            {move||{
                if terkunci.get(){return view!{<p class="gr-box"><a href=awal>"Periksa sesi untuk membuka kembali"</a></p>}.into_any();}
                data.with(|d|{
                    if d.is_null(){return pesan("Memuat ruang guru…");}
                    if let Some(e)=d["error"].as_str(){return pesan(e);}
                    if !param("draf").is_empty() || !param("baru").is_empty(){
                        return editor::tampil(d,awal);
                    }
                    riwayat::tampil(d,jurnal,filter)
                })
            }}
        </div>
    }.into_any()
}

fn nama(jenis: &str) -> &'static str {
    match jenis {
        "jurnal" => "Jurnal mengajar",
        "perangkat" => "Buku Kerja 1 dan 2",
        "hasil-ajar" => "Buku Kerja 3",
        "evaluasi-diri" => "Buku Kerja 4",
        _ => "Catatan",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hanya_jenis_guru_memiliki_jalur() {
        for jenis in ["perangkat", "hasil-ajar", "evaluasi-diri"] {
            assert_eq!(tujuan(jenis), Some(Halaman::BukuKerja.jalur().as_str()));
        }
        assert_eq!(tujuan("jurnal"), Some(Halaman::Jurnal.jalur().as_str()));
        assert_eq!(tujuan("piket"), None);
    }
    #[test]
    fn filter_jurnal_mempertahankan_halaman_dan_lingkup() {
        let filter = Filter {
            bulan: "2026-10".into(),
            halaman: vec![90, 55],
            ..Default::default()
        };
        let v = filter.permintaan(true);
        assert_eq!(v["sebelum"], 55);
        assert_eq!(v["semua"], false);
        assert_eq!(v["ruang"], "jurnal");
    }
}
