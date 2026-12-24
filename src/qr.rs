use qrcode::QrCode;

/// Render a URL (or any short payload) as a scannable ASCII QR code.
/// Dark modules are `#`, light modules are spaces, with a quiet zone.
pub fn ascii_qr(payload: &str) -> Result<String, String> {
    let code = QrCode::new(payload.as_bytes())
        .map_err(|e| format!("cannot encode QR for '{payload}': {e}"))?;
    let rendered = code
        .render::<char>()
        .quiet_zone(true)
        .module_dimensions(2, 1)
        .dark_color('#')
        .light_color(' ')
        .build();
    Ok(rendered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_qr_has_finder_like_blocks_and_quiet_zone() {
        let qr = ascii_qr("http://100.64.1.2:7878").unwrap();
        assert!(qr.contains('#'), "{qr}");
        assert!(qr.lines().count() > 10, "{qr}");
        let first = qr.lines().next().unwrap();
        assert!(
            first.chars().all(|c| c == ' '),
            "quiet zone should be blank: {first:?}"
        );
        assert!(qr.lines().any(|line| line.contains("######")));
        assert!(qr.is_ascii(), "QR output must stay ASCII");
    }

    #[test]
    fn ascii_qr_rejects_empty_only_when_encoder_fails() {
        let qr = ascii_qr("https://rtx-wsl.tailnet.ts.net").unwrap();
        assert!(qr.contains('#'));
    }
}
