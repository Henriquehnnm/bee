pub fn bytes_to_human(bytes: u64) -> String {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const KIB: f64 = 1024.0;
    let bytes_f: f64 = bytes as f64;

    if bytes_f >= GIB {
        format!("{:.1} Gi", bytes_f / GIB)
    } else if bytes_f >= MIB {
        format!("{} Mi", (bytes_f / MIB) as u64)
    } else if bytes_f >= KIB {
        format!("{} Ki", (bytes_f / KIB) as u64)
    } else {
        format!("{} B", bytes)
    }
}
