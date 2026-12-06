// SPDX-License-Identifier: GPL-3.0-or-later
// Integration test for SigmaOS-libappindicator.
// Exercises the public API the same way downstream components would.

use sigmaos_libappindicator::{Component, Tool, ToolError};

#[test]
fn tool_dispatch_roundtrip() {
    let tool = Tool::new("sigma-libappindicator").expect("valid name");
    assert_eq!(tool.name(), "sigma-libappindicator");
    assert!(tool.run(&["status"]).unwrap().contains("ready"));
    assert!(tool.run(&["version"]).unwrap().contains("0.1.0"));
    assert!(matches!(
        tool.run(&["bogus"]),
        Err(ToolError::UnknownCommand(_))
    ));
}

#[test]
fn component_handle_constructs() {
    let _ = Component::new();
}
