#![cfg(windows)]

#[test]
fn cleanup_accepts_only_the_unchanged_unlocked_fixture() {
    use shieldplus_windows::fs::{cleanup_file_identity, remove_reviewed_file};

    let folder = tempfile::tempdir().expect("fixture directory");
    let path = std::fs::canonicalize(folder.path())
        .unwrap()
        .join("temporary.txt");
    std::fs::write(&path, b"previewed").expect("write fixture");
    let original = cleanup_file_identity(&path).expect("preview");
    std::fs::write(&path, b"changed since preview").expect("modify benign fixture");
    assert!(remove_reviewed_file(&path, &original).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"changed since preview");

    let current = cleanup_file_identity(&path).expect("new preview");
    let reader = std::fs::File::open(&path).expect("open fixture");
    assert!(remove_reviewed_file(&path, &current).is_err());
    drop(reader);
    assert_eq!(remove_reviewed_file(&path, &current).unwrap(), 21);
    assert!(!path.exists());
}

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use shieldplus_contracts::{security_intel::SignatureTrustStatus, utilities::ShredMediaKind};
use shieldplus_windows::{
    fs::{
        detect_media_kind, enumerate_fixed_drives, inspect_file_identity, is_hidden_file,
        is_reparse_point, query_disk_space, run_directory_watcher,
    },
    inspect::inspect_pe_and_trust,
    network::{list_active_connections, query_firewall_profiles, scoped_rule_name},
    pipe::{accept_pipe_client, connect_pipe, current_process_user_sid},
    system::{
        audit_exploit_mitigations, list_drivers, list_startup_items, query_hardware_metrics,
        query_power_and_gaming_state, query_recycle_bin, read_camera_mic_telemetry,
        read_installed_software_detailed, read_os_and_installed_software,
    },
};

#[test]
fn authenticated_named_pipe_round_trips_and_identifies_caller_sid() {
    let pipe_name = format!(r"\\.\pipe\ShieldPlusTestPipe-{}", std::process::id());
    let expected_sid = current_process_user_sid().expect("current user SID must resolve");
    let server_pipe = pipe_name.clone();

    let server = thread::spawn(move || {
        let (mut stream, identity) =
            accept_pipe_client(&server_pipe, false, true).expect("accept local pipe client");
        assert_eq!(identity.pid, std::process::id());
        assert_eq!(identity.sid, expected_sid);
        assert!(identity.is_same_user);
        let msg = stream.read_frame().expect("read request frame");
        assert_eq!(msg, b"ping");
        stream.write_frame(b"pong").expect("write response frame");
    });

    thread::sleep(Duration::from_millis(40));
    let mut client =
        connect_pipe(&pipe_name, Duration::from_secs(2)).expect("connect to local pipe server");
    client.write_frame(b"ping").expect("send frame");
    let reply = client.read_frame().expect("read reply frame");
    assert_eq!(reply, b"pong");
    server.join().expect("server thread completes");
}

#[test]
fn filesystem_adapters_inspect_identity_media_drives_and_watch_events() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file_path = dir.path().join("sample.txt");
    std::fs::write(&file_path, b"hello shieldplus").expect("write fixture");

    assert!(!is_reparse_point(&file_path));
    let ident = inspect_file_identity(&file_path).expect("inspect handle identity");
    assert_eq!(ident.size_bytes, 16);
    assert!(!ident.is_reparse_point);
    assert_ne!(ident.file_index, 0);

    let media = detect_media_kind(&file_path);
    assert!(matches!(
        media,
        ShredMediaKind::Ssd
            | ShredMediaKind::Hdd
            | ShredMediaKind::Removable
            | ShredMediaKind::Unknown
    ));

    let fixed = enumerate_fixed_drives();
    assert_ne!(fixed, Vec::<std::path::PathBuf>::new());
    let space = query_disk_space(dir.path()).expect("query disk space");
    assert!(space.0 > 0);

    let stop = Arc::new(AtomicBool::new(false));
    let stop_clone = Arc::clone(&stop);
    let watch_dir = dir.path().to_path_buf();
    let seen_create = Arc::new(AtomicBool::new(false));
    let seen_clone = Arc::clone(&seen_create);

    let watcher = thread::spawn(move || {
        let _ = run_directory_watcher(&watch_dir, &stop_clone, true, |batch| {
            if batch
                .events
                .iter()
                .any(|ev| ev.path.ends_with("watched.txt"))
            {
                seen_clone.store(true, Ordering::Relaxed);
            }
        });
    });
    thread::sleep(Duration::from_millis(200));
    std::fs::write(dir.path().join("watched.txt"), b"event").expect("create watched file");
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while !seen_create.load(Ordering::Relaxed) && std::time::Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
    }
    stop.store(true, Ordering::Relaxed);
    watcher.join().expect("watcher stops cleanly");
    assert!(seen_create.load(Ordering::Relaxed));
}

#[test]
fn network_and_system_adapters_return_real_windows_telemetry() {
    assert_eq!(scoped_rule_name("TestApp"), "ShieldPlus - TestApp");
    assert_eq!(
        scoped_rule_name("ShieldPlus - TestApp"),
        "ShieldPlus - TestApp"
    );

    let profiles = query_firewall_profiles();
    assert_eq!(profiles.len(), 3);

    let conns = list_active_connections(64);
    assert_ne!(conns.len(), 0);

    let (_on_battery, _fullscreen) = query_power_and_gaming_state();
    let _privacy = read_camera_mic_telemetry();
    let (os_ver, build, _apps) = read_os_and_installed_software();
    assert_ne!(os_ver, "");
    assert_ne!(build, "");

    let mitigations = audit_exploit_mitigations();
    assert!(mitigations.len() >= 5);

    let _startup = list_startup_items();
    let drivers = list_drivers(20);
    assert_ne!(drivers.len(), 0);
}

#[test]
fn sprint10_and_11_pe_trust_hardware_recycle_and_hidden_adapters() {
    let notepad = std::path::Path::new(r"C:\Windows\System32\notepad.exe");
    let hex = "aa".repeat(32);
    let notepad_info = inspect_pe_and_trust(notepad, hex);
    assert!(notepad_info.is_pe);
    assert!(notepad_info.is_64_bit);
    assert!(notepad_info.section_count > 0);
    assert_eq!(
        notepad_info.signature_status,
        SignatureTrustStatus::Verified
    );
    assert!(notepad_info.publisher.is_some());

    let dir = tempfile::tempdir().expect("tempdir");
    let junk = dir.path().join("malformed_pe.bin");
    std::fs::write(&junk, b"MZ\x00\x00\xff\xff\xff\xff").expect("write malformed pe");
    let junk_info = inspect_pe_and_trust(&junk, "0".repeat(64));
    assert!(!junk_info.is_pe);
    assert_eq!(junk_info.signature_status, SignatureTrustStatus::Unsigned);

    let hidden_path = dir.path().join("hidden.txt");
    std::fs::write(&hidden_path, b"hidden").expect("write file");
    assert!(!is_hidden_file(&hidden_path));

    let hw = query_hardware_metrics();
    assert!(hw.memory_total_bytes > 0);
    assert!(hw.memory_used_percent <= 100);
    assert_ne!(hw.disks.len(), 0);
    if hw.cpu_temp_celsius.is_none() {
        assert_eq!(hw.temp_status, "Unknown");
    }

    let rb = query_recycle_bin();
    assert!(rb.error.is_none());

    let software = read_installed_software_detailed();
    assert_ne!(software.len(), 0);
}

#[test]
fn sprint13_scan_drives_and_winhttp_allowlist() {
    use shieldplus_windows::{fs::list_scan_drives, http::parse_allowed_https_url};

    let drives = list_scan_drives();
    assert_ne!(drives.len(), 0);
    assert!(
        drives
            .iter()
            .any(|d| d.drive_kind == "fixed" && d.total_bytes > 0)
    );

    assert!(
        parse_allowed_https_url("http://api.github.com/repos/Adrian463588/ShieldPlus/releases")
            .is_err()
    );
    assert!(parse_allowed_https_url("https://example.com/file.exe").is_err());
    let (host, port, path) = parse_allowed_https_url(
        "https://api.github.com/repos/Adrian463588/ShieldPlus/releases?per_page=10",
    )
    .expect("approved GitHub API host allowed");
    assert_eq!(host, "api.github.com");
    assert_eq!(port, 443);
    assert_eq!(path, "/repos/Adrian463588/ShieldPlus/releases?per_page=10");
}

#[test]
fn sprint14_firewall_normalization_port_validation_and_arg_quoting() {
    use shieldplus_windows::network::{
        format_windows_command_arg, normalize_firewall_application_path,
        sanitize_firewall_port_spec,
    };

    // Wildcard '*' or 'any' or empty must map to None so COM SetApplicationName is omitted.
    assert_eq!(normalize_firewall_application_path("*"), None);
    assert_eq!(normalize_firewall_application_path("  *  "), None);
    assert_eq!(normalize_firewall_application_path("ANY"), None);
    assert_eq!(normalize_firewall_application_path(""), None);
    assert_eq!(
        normalize_firewall_application_path(r" C:\Program Files\App\app.exe "),
        Some(r"C:\Program Files\App\app.exe".to_owned())
    );
    assert_eq!(
        normalize_firewall_application_path(r#" "C:\Program Files\App\app.exe" "#),
        Some(r"C:\Program Files\App\app.exe".to_owned())
    );
    assert_eq!(normalize_firewall_application_path(r#" "*" "#), None);

    // Port spec accepts digits, ranges, and comma lists, rejecting arbitrary text or injection.
    assert_eq!(
        sanitize_firewall_port_spec("443"),
        Ok(Some("443".to_owned()))
    );
    assert_eq!(
        sanitize_firewall_port_spec("80, 443, 8000-8080"),
        Ok(Some("80,443,8000-8080".to_owned()))
    );
    assert_eq!(sanitize_firewall_port_spec(""), Ok(None));
    assert_eq!(sanitize_firewall_port_spec("*"), Ok(None));
    assert!(sanitize_firewall_port_spec("443; calc.exe").is_err());

    // Windows CreateProcess/ShellExecute argument quoting preserves paths with spaces safely.
    assert_eq!(
        format_windows_command_arg(r"C:\Program Files\App\app.exe"),
        "\"C:\\Program Files\\App\\app.exe\""
    );
    assert_eq!(
        format_windows_command_arg("Block Telemetry"),
        "\"Block Telemetry\""
    );
    assert_eq!(format_windows_command_arg("simple"), "simple");
}

#[test]
fn sprint15_firewall_path_existence_and_access_denied_detection() {
    use shieldplus_windows::network::{
        is_windows_access_denied_error, validate_firewall_application_path,
    };

    assert_eq!(validate_firewall_application_path("*"), Ok(None));
    assert_eq!(
        validate_firewall_application_path(r#""C:\Windows\System32\notepad.exe""#),
        Ok(Some(r"C:\Windows\System32\notepad.exe".to_owned()))
    );
    assert!(validate_firewall_application_path("notepad.exe").is_err());
    assert!(validate_firewall_application_path(r"C:\MissingDir\missing.exe").is_err());

    assert!(is_windows_access_denied_error(
        "Access is denied. (0x80070005)"
    ));
    assert!(is_windows_access_denied_error(
        "Applying firewall rule requires elevation or policy access"
    ));
    assert!(!is_windows_access_denied_error("Invalid local port 'abc'"));
}

#[test]
fn s13r_f06_static_pe_matrix_handles_signed_unsigned_packed_and_corrupt_safely() {
    let dir = tempfile::tempdir().expect("tempdir");

    // 1. Valid synthetic unsigned 64-bit PE with `.text` and packed `UPX0` sections
    let mut synthetic_pe = vec![0_u8; 0x148 + 80];
    synthetic_pe[0..2].copy_from_slice(b"MZ");
    synthetic_pe[0x3C..0x40].copy_from_slice(&0x40_u32.to_le_bytes());
    synthetic_pe[0x40..0x44].copy_from_slice(&0x0000_4550_u32.to_le_bytes());
    synthetic_pe[0x44..0x46].copy_from_slice(&0x8664_u16.to_le_bytes());
    synthetic_pe[0x46..0x48].copy_from_slice(&2_u16.to_le_bytes());
    synthetic_pe[0x48..0x4C].copy_from_slice(&1_764_000_000_u32.to_le_bytes());
    synthetic_pe[0x54..0x56].copy_from_slice(&240_u16.to_le_bytes());
    synthetic_pe[0x58..0x5A].copy_from_slice(&0x020B_u16.to_le_bytes());
    synthetic_pe[0x58 + 68..0x58 + 70].copy_from_slice(&3_u16.to_le_bytes());
    synthetic_pe[0x148..0x14D].copy_from_slice(b".text");
    synthetic_pe[0x148 + 40..0x148 + 44].copy_from_slice(b"UPX0");

    let unsigned_path = dir.path().join("synthetic_packed.exe");
    std::fs::write(&unsigned_path, &synthetic_pe).expect("write synthetic PE");
    let unsigned_info = inspect_pe_and_trust(&unsigned_path, "bb".repeat(32));
    assert!(unsigned_info.is_pe);
    assert!(unsigned_info.is_64_bit);
    assert_eq!(unsigned_info.section_count, 2);
    assert_eq!(unsigned_info.section_names, vec![".text", "UPX0"]);
    assert_eq!(
        unsigned_info.signature_status,
        SignatureTrustStatus::Unsigned
    );
    assert!(
        unsigned_info.warnings.iter().any(|w| w.contains("UPX0")),
        "expected packed section warning, got {:?}",
        unsigned_info.warnings
    );
    assert!(unsigned_info.error.is_none());

    // 2. Out-of-bounds e_lfanew must fail closed without panicking
    let mut oob_pe = vec![0_u8; 128];
    oob_pe[0..2].copy_from_slice(b"MZ");
    oob_pe[0x3C..0x40].copy_from_slice(&0x7FFF_FFFF_u32.to_le_bytes());
    let oob_path = dir.path().join("oob.exe");
    std::fs::write(&oob_path, &oob_pe).expect("write oob PE");
    let oob_info = inspect_pe_and_trust(&oob_path, "cc".repeat(32));
    assert!(!oob_info.is_pe);
    assert!(oob_info.error.is_none());

    // 3. Truncated section table with absurd section count stays bounded (<= 64)
    let mut flood_pe = synthetic_pe;
    flood_pe[0x46..0x48].copy_from_slice(&u16::MAX.to_le_bytes());
    let flood_path = dir.path().join("truncated_sections.exe");
    std::fs::write(&flood_path, &flood_pe).expect("write flood PE");
    let flood_info = inspect_pe_and_trust(&flood_path, "dd".repeat(32));
    assert!(flood_info.is_pe);
    assert!(flood_info.section_names.len() <= 64);
    assert!(flood_info.error.is_none());
}
