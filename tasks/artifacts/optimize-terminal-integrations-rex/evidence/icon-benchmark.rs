use std::time::Instant;
fn main() {
    std::thread::spawn(|| {
    for (name, path) in [
        ("terminal", "/System/Applications/Utilities/Terminal.app"),
        ("iterm2", "/Applications/iTerm.app"),
        ("ghostty", "/Applications/Ghostty.app"),
        ("rex", "/Applications/Rex.app"),
    ] {
        let start = Instant::now();
        let bytes = fig_verge::platform::file_icon(path).expect("icon");
        let cold = start.elapsed();
        let start = Instant::now();
        let cached = fig_verge::platform::file_icon(path).expect("cached icon");
        let warm = start.elapsed();
        assert_eq!(bytes, cached);
        std::fs::write(format!("tasks/artifacts/optimize-terminal-integrations-rex/evidence/{name}.png"), &bytes).unwrap();
        println!("{name}: cold_us={} cached_us={} bytes={}", cold.as_micros(), warm.as_micros(), bytes.len());
    }
    }).join().unwrap();
}
