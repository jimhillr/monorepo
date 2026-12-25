use super::*;

const MAIL: &str = "Authentication-Results: mx.cloudflare.net;\r\n\
    \tdkim=pass header.d=example.com;\r\n\
    \tdmarc=pass (p=reject); spf=softfail smtp.mailfrom=example.com\r\n\
    Authentication-Results: mx.cloudflare.net; spf=pass\r\n\
    From: Ana <ana@example.com>\r\n\
    Message-ID: <abc@example.com>\r\n\
    Subject: hi\r\n\
    \r\n\
    Precedence: bulk\r\n";

const HOST: &str = "privacy@blue-eel.jimhillr.com";

#[test]
fn each_address_answers_from_itself() {
    for (address, what) in FORMS {
        let sent = answer(address, "ana@example.com", MAIL.as_bytes(), 7).unwrap();
        assert!(sent.contains(&format!("<{address}>\r\n")), "{sent}");
        assert!(sent.contains("To: <ana@example.com>\r\n"));
        assert!(sent.contains("In-Reply-To: <abc@example.com>\r\n"));
        assert!(sent.contains(what));
        assert!(sent.contains("SPF softfail, DKIM pass, DMARC pass."));
        assert!(!sent.replace("\r\n", "").contains('\n'), "a bare line feed");
    }
}

#[test]
fn an_address_not_on_trial_is_refused() {
    assert_eq!(form("Privacy@Blue-Eel.jimhillr.com").unwrap().0, HOST);
    assert!(
        answer(
            "privacy@jimhillr.com",
            "ana@example.com",
            MAIL.as_bytes(),
            1
        )
        .is_none()
    );
}

#[test]
fn only_cloudflares_first_result_counts() {
    assert_eq!(verdict(MAIL.as_bytes(), "spf"), "softfail");
    let forged = MAIL.replacen("mx.cloudflare.net", "evil.example", 1);
    assert_eq!(verdict(forged.as_bytes(), "spf"), "missing");
    assert_eq!(verdict(b"From: a@b.c\r\n\r\n", "dmarc"), "missing");
}

#[test]
fn robots_and_odd_senders_get_no_answer() {
    assert!(may_answer("ana@example.com", MAIL.as_bytes()));
    for line in [
        "Auto-Submitted: auto-replied",
        "Precedence: list",
        "List-Id: <x.example>",
    ] {
        let mail = format!("{line}\r\n{MAIL}");
        assert!(!may_answer("ana@example.com", mail.as_bytes()), "{line}");
    }
    for sender in ["", "<>", "a@b.c\r\nBcc: d@e.f", "a@b@c"] {
        assert!(!may_answer(sender, MAIL.as_bytes()), "{sender:?}");
    }
    let no_id = MAIL.replace("Message-ID", "X-Id");
    assert!(!may_answer("ana@example.com", no_id.as_bytes()));
}
