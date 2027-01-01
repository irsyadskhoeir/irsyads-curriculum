//! Simulasi pada jadwal reguler. Tidak menugaskan guru atau mengubah jadwal.
use super::{
    model::{kode, pekan, Slot},
    HARI, KELAS,
};
use crate::Halaman;
use leptos::prelude::*;

#[derive(Clone, Copy)]
struct Jam {
    h: usize,
    k: usize,
    posisi: usize,
}

impl Jam {
    fn slot(self) -> &'static Slot {
        &pekan().hari[self.h][self.posisi]
    }

    fn urutan(self, banyak: usize) -> Option<&'static [Slot]> {
        let bagian = pekan().hari[self.h].get(self.posisi..self.posisi + banyak)?;
        let asal = bagian.first()?.kelas.get(self.k)?;
        bagian
            .windows(2)
            .all(|dua| dua[0].akhir == dua[1].mulai && dua[1].kelas.get(self.k) == Some(asal))
            .then_some(bagian)
    }

    fn pasangan(self, banyak: usize) -> Vec<Self> {
        let Some(asal) = self.urutan(banyak) else {
            return vec![];
        };
        let guru = self.slot().kelas[self.k].0;
        let mut opsi = vec![];
        for (h, hari) in pekan().hari.iter().enumerate() {
            for posisi in 0..hari.len() {
                let lain = Self {
                    h,
                    k: self.k,
                    posisi,
                };
                let Some(tujuan) = lain.urutan(banyak) else {
                    continue;
                };
                let rekan = lain.slot().kelas[self.k].0;
                if guru != rekan && bebas(asal, rekan) && bebas(tujuan, guru) {
                    opsi.push(lain);
                }
            }
        }
        opsi
    }

    fn rentang(self, banyak: usize) -> String {
        let s = self.slot();
        let rentang = if banyak == 1 {
            s.jp.to_string()
        } else {
            format!("{}–{}", s.jp, usize::from(s.jp) + banyak - 1)
        };
        format!("{} · JP {rentang}", HARI[self.h])
    }

    fn teks(self, banyak: usize) -> String {
        format!("{} · {}", self.rentang(banyak), self.slot().kelas[self.k].1)
    }

    fn rincian(self, banyak: usize) -> String {
        let s = self.slot();
        let akhir = &pekan().hari[self.h][self.posisi + banyak - 1];
        format!("{} · {}–{} WIB", s.kelas[self.k].1, s.mulai, akhir.akhir)
    }
}

fn bebas(blok: &[Slot], guru: usize) -> bool {
    blok.iter()
        .all(|s| !s.kelas.iter().any(|(g, _)| *g == guru))
}

pub(super) fn pembanding(h: usize, k: usize, posisi: usize) -> impl IntoView {
    let buka = RwSignal::new(false);
    view! {
        <button class="kb-banding" aria-expanded=move||buka.get().to_string() on:click=move |_|buka.update(|v|*v = !*v)>
            {move ||if buka.get(){"Tutup simulasi"}else{"Cek bentrok tukar jam"}}
        </button>
        {move ||buka.get().then(||pilih(Jam{h,k,posisi}))}
    }
}

fn pilih(awal: Jam) -> impl IntoView {
    let jumlah = RwSignal::new(1_usize);
    let maksimum = (1..=pekan().hari[awal.h].len())
        .take_while(|&n| awal.urutan(n).is_some())
        .count();
    view! {
        <section class="kb-tukar">
            <h3>{format!("Tukar jam · {}",KELAS[awal.k])}</h3>
            <label>"Durasi pelajaran"
                <select on:change=move|e|{
                    if let Ok(n)=event_target_value(&e).parse::<usize>(){
                        if (1..=maksimum).contains(&n){jumlah.set(n);}
                    }
                }>
                    {(1..=maksimum).map(|n|view!{<option value=n.to_string()>{format!("{n} JP · {} menit",40*n)}</option>}).collect_view()}
                </select>
            </label>
            {move || opsi(awal, jumlah.get())}
        </section>
    }
}

fn opsi(awal: Jam, jp: usize) -> AnyView {
    let calon = awal.pasangan(jp);
    if calon.is_empty() {
        return view!{<p role="status">"Tidak ada jam pengganti dengan durasi yang sama tanpa bentrok. Konsultasikan dengan Wakakur."</p>}.into_any();
    }
    let n = calon.len();
    let ganti = RwSignal::new(0_usize);
    let tujuan_tersedia = StoredValue::new(calon.clone());
    let dipilih = move || tujuan_tersedia.with_value(|daftar| daftar[ganti.get()]);
    let url = move || {
        let tujuan = dipilih();
        let encode = |s: &str| {
            js_sys::encode_uri_component(s)
                .as_string()
                .unwrap_or_default()
        };
        format!(
            "{}?baru=tukar-jam&kelas={}&jam={}&jam_ganti={}",
            Halaman::Ajuan.jalur(),
            KELAS[awal.k],
            encode(&awal.teks(jp)),
            encode(&tujuan.teks(jp))
        )
    };
    view!{
        <label>{format!("{n} pilihan tanpa bentrok mengajar")}
            <select on:change=move|e|{if let Ok(i)=event_target_value(&e).parse::<usize>(){if i<n{ganti.set(i);}}}>
                {calon.iter().enumerate().map(|(i,j)|view!{
                    <option value=i.to_string()>{format!("{} · {}",kode(j.slot().kelas[j.k].0),j.rentang(jp))}</option>
                }).collect_view()}
            </select>
        </label>
        <output aria-live="polite">{move ||dipilih().rincian(jp)}</output>
        <p>"Simulasi memeriksa kedua pengampu pada jadwal reguler. Periksa tanggal, piket, dan izin. Rekan guru dan Wakakur tetap perlu menyetujui."</p>
        <a href=url>"Siapkan tukar jam"</a>
    }.into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tukar_hanya_jika_kedua_guru_bebas_dan_durasi_sama() {
        let mut teruji = [false; 3];
        for (h, hari) in pekan().hari.iter().enumerate() {
            for (posisi, s) in hari.iter().enumerate() {
                for (k, (guru, _)) in s.kelas.iter().enumerate() {
                    let jam = Jam { h, k, posisi };
                    for jp in 1..=3 {
                        for lain in jam.pasangan(jp) {
                            teruji[jp - 1] = true;
                            let rekan = lain.slot().kelas[k].0;
                            assert_ne!(*guru, rekan);
                            for jeda in 0..jp {
                                let a = &hari[posisi + jeda];
                                let b = &pekan().hari[lain.h][lain.posisi + jeda];
                                assert_eq!(a.kelas[k], s.kelas[k]);
                                assert_eq!(b.kelas[k], lain.slot().kelas[k]);
                                assert!(!a.kelas.iter().any(|(g, _)| *g == rekan));
                                assert!(!b.kelas.iter().any(|(g, _)| g == guru));
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(teruji, [true; 3]);
    }
}
