/// Reset password admin ke "admin123"
fn main() {
    let db = rusqlite::Connection::open("data/cbt.db").expect("DB tidak ditemukan");
    
    // Lihat akun
    let r: Vec<(i64, String, String)> = {
        let mut st = db.prepare("SELECT id_pengawas, username, nama FROM pengawas").unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap()
           .filter_map(|r| r.ok()).collect()
    };
    println!("Akun ditemukan: {} akun", r.len());
    for a in &r { println!("  ID={} username={} nama={}", a.0, a.1, a.2); }

    if r.is_empty() {
        // Buat akun baru
        let hash = bcrypt::hash("admin123", 10).unwrap();
        db.execute("INSERT INTO pengawas (nama,username,password,kode_reset) VALUES ('Administrator','admin',?1,'RESET0001')", [&hash]).unwrap();
        println!("✓ Akun admin DIBUAT  — password: admin123");
    } else {
        let hash = bcrypt::hash("admin123", 10).unwrap();
        db.execute("UPDATE pengawas SET password=?1 WHERE username=?2", [&hash, &r[0].1]).unwrap();
        println!("✓ Password '{}' direset → admin123", r[0].1);
    }
}
