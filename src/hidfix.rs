//! Linux: the wired AK820 Pro (`0C45:8009`) declares its boot keyboard key array
//! with Usage Maximum `0x65`, while the firmware sends `0x68..=0x73` for keys
//! remapped to F13-F24. The kernel drops usages above the declared maximum, so
//! those keys do nothing. `udev/hid-bpf/` holds a HID-BPF fixup that raises the
//! maximum to `0xFF`; this module tells whether a keyboard still needs it.
//! The 2.4G receiver (`0C45:FEFE`) and Bluetooth already declare `0xFF` and are not affected.

/// Offset of `Usage Maximum (0x65)` (`2A 65 00`) in the 65-byte descriptor.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const USAGE_MAX_OFFSET: usize = 59;
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const RDESC_LEN: usize = 65;

/// Whether `rdesc` is the unpatched wired boot keyboard descriptor.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn needs_fix(rdesc: &[u8]) -> bool {
    rdesc.len() == RDESC_LEN && rdesc[USAGE_MAX_OFFSET..USAGE_MAX_OFFSET + 3] == [0x2A, 0x65, 0x00]
}

/// True when a wired AK820 Pro is plugged in whose F13-F24 keys the kernel drops
/// (the HID-BPF fixup in `udev/hid-bpf/` is not loaded). Always false off Linux.
pub fn extended_keys_dropped() -> bool {
    #[cfg(target_os = "linux")]
    {
        let Ok(dir) = std::fs::read_dir("/sys/bus/hid/devices") else {
            return false;
        };
        dir.flatten().any(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy().to_ascii_uppercase();
            name.starts_with("0003:0C45:8009.")
                && std::fs::read(e.path().join("report_descriptor")).is_ok_and(|d| needs_fix(&d))
        })
    }
    #[cfg(not(target_os = "linux"))]
    false
}

/// Message shown when `keys` (remapped key names) target F13-F24 and the wired
/// keyboard would drop them.
pub fn warning(keys: &[String]) -> Option<String> {
    if keys.is_empty() || !extended_keys_dropped() {
        return None;
    }
    Some(format!(
        "{} remapped to F13-F24, which Linux ignores on the wired AK820 Pro until the HID-BPF fix is \
         installed (`./install.sh --hid-bpf`, see udev/hid-bpf/README.md). The 2.4G receiver and Bluetooth are not affected.",
        keys.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIRED: &str = "05010906a101050719e029e71500250175019508810295017508810195057501050819012905910295017503910195067508150026ff00050719002a65008100c0";

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    #[test]
    fn detects_unpatched_descriptor() {
        let mut d = hex(WIRED);
        assert!(needs_fix(&d));
        d[USAGE_MAX_OFFSET + 1] = 0xFF;
        assert!(!needs_fix(&d));
        assert!(!needs_fix(&d[..40]));
    }
}
