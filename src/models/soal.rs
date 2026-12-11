use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Soal {
    pub id_soal: i64,
    pub id_paket: i64,
    pub jenis: String,
    pub teks_soal: String,
    pub gambar: Option<String>,
    pub opsi_a: Option<String>,
    pub opsi_b: Option<String>,
    pub opsi_c: Option<String>,
    pub opsi_d: Option<String>,
    pub opsi_e: Option<String>,
    pub kunci_jawaban: Option<String>,
    pub kunci_teks: Option<String>,
    pub poin: f64,
    pub urutan: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoalPilihan {
    pub id_pilihan: i64,
    pub id_soal: i64,
    pub teks: String,
    pub urutan_benar: i64,
}

pub fn label_pilihan(index: usize) -> String {
    let mut value = index + 1;
    let mut label = String::new();
    while value > 0 {
        let digit = (value - 1) % 26;
        label.insert(0, char::from(b'A' + digit as u8));
        value = (value - 1) / 26;
    }
    label
}

#[cfg(test)]
mod tests {
    use super::label_pilihan;

    #[test]
    fn option_labels_continue_after_z() {
        assert_eq!(label_pilihan(0), "A");
        assert_eq!(label_pilihan(25), "Z");
        assert_eq!(label_pilihan(26), "AA");
        assert_eq!(label_pilihan(27), "AB");
    }
}
