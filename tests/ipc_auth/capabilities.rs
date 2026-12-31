// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::ipc::{AuditLog, Capability, ClientIdentity, ErrorCode, Operation, authorize};

#[test]
fn capability_matrix_and_authorization_are_explicit() {
    let control = ClientIdentity {
        capability: Capability::Control,
        owner: 0,
    };
    let own = ClientIdentity {
        capability: Capability::OwnPane,
        owner: 1,
    };
    let read_only = ClientIdentity {
        capability: Capability::ReadOnly,
        owner: 2,
    };
    assert!(authorize(control, Operation::Input, Some(1)).is_ok());
    assert!(authorize(control, Operation::Shutdown, None).is_ok());
    assert!(authorize(own, Operation::Input, Some(1)).is_ok());
    assert_eq!(
        authorize(own, Operation::Input, Some(0)),
        Err(ErrorCode::Forbidden)
    );
    assert_eq!(
        authorize(own, Operation::Close, Some(0)),
        Err(ErrorCode::Forbidden)
    );
    assert!(authorize(own, Operation::New, None).is_ok());
    assert_eq!(
        authorize(read_only, Operation::New, None),
        Err(ErrorCode::Forbidden)
    );
    assert!(authorize(read_only, Operation::Read, Some(0)).is_ok());
    assert!(authorize(read_only, Operation::Attach, Some(0)).is_ok());
    assert_eq!(
        authorize(read_only, Operation::Input, Some(0)),
        Err(ErrorCode::Forbidden)
    );
    assert_eq!(
        authorize(read_only, Operation::Shutdown, None),
        Err(ErrorCode::Forbidden)
    );
    assert_eq!(
        Capability::OwnPane.grant(Capability::Control),
        Capability::OwnPane
    );
    assert_eq!(
        Capability::Control.grant(Capability::ReadOnly),
        Capability::ReadOnly
    );
}

#[test]
fn audit_log_is_bounded_and_sanitized() {
    let audit = AuditLog::new();
    for index in 0..100 {
        audit.record(format!("deny op=input\x07 idx={index}"));
    }
    let entries = audit.snapshot();
    assert_eq!(entries.len(), 64);
    assert!(entries[0].contains("idx=36"));
    assert!(entries.iter().all(|entry| !entry.contains('\x07')));
}
