//! The Keychain test binary of REQ-PLT-06 / REQ-PLT-27. Sign it with Riffle's Developer ID and
//! a provisioning profile that grants Riffle's access group (and a second test group), then:
//!
//! - `riffle-keychain-probe --group <group> --account <item account>`: SecItemCopyMatching on
//!   the data-protection Keychain, service `Riffle`; prints the status and attributes.
//! - `riffle-keychain-probe --list`: no access group, `kSecMatchLimitAll`; prints each item's
//!   access group.
//! - add `--login-keychain` to query the file-based login keychain instead.
//!
//! It prints attributes only, never secret values.

#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use core_foundation::array::CFArray;
    use core_foundation::base::{CFType, TCFType};
    use core_foundation::boolean::CFBoolean;
    use core_foundation::dictionary::CFDictionary;
    use core_foundation::string::CFString;
    use security_framework_sys::item::*;
    use security_framework_sys::keychain_item::SecItemCopyMatching;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    let list = args.iter().any(|a| a == "--list");
    let login = args.iter().any(|a| a == "--login-keychain");
    let k = |s| unsafe { CFString::wrap_under_get_rule(s) };
    let mut pairs: Vec<(CFString, CFType)> = unsafe {
        vec![
            (k(kSecClass), k(kSecClassGenericPassword).as_CFType()),
            (k(kSecAttrService), CFString::new("Riffle").as_CFType()),
            (k(kSecUseDataProtectionKeychain), CFBoolean::from(!login).as_CFType()),
            (k(kSecReturnAttributes), CFBoolean::true_value().as_CFType()),
            (k(kSecMatchLimit), k(kSecMatchLimitAll).as_CFType()),
        ]
    };
    if let Some(group) = flag("--group") {
        pairs.push((unsafe { k(kSecAttrAccessGroup) }, CFString::new(&group).as_CFType()));
    }
    if let Some(account) = flag("--account") {
        pairs.push((unsafe { k(kSecAttrAccount) }, CFString::new(&account).as_CFType()));
    }
    if !list && flag("--account").is_none() && flag("--group").is_none() {
        eprintln!("usage: riffle-keychain-probe (--list | --group G [--account A]) [--login-keychain]");
        return std::process::ExitCode::from(2);
    }
    let query = CFDictionary::from_CFType_pairs(&pairs);
    let mut result: core_foundation::base::CFTypeRef = std::ptr::null();
    let status = unsafe { SecItemCopyMatching(query.as_concrete_TypeRef(), &mut result) };
    let name = match status {
        0 => "errSecSuccess",
        -25300 => "errSecItemNotFound",
        -34018 => "errSecMissingEntitlement",
        _ => "other",
    };
    println!("status {status} ({name})");
    if status == 0 && !result.is_null() {
        let items: CFArray<CFDictionary<CFString, CFType>> = unsafe { CFArray::wrap_under_create_rule(result as _) };
        let (acct, grp) = unsafe { (k(kSecAttrAccount), k(kSecAttrAccessGroup)) };
        for item in items.iter() {
            let get = |key: &CFString| {
                item.find(key).and_then(|v| v.downcast::<CFString>()).map(|s| s.to_string()).unwrap_or_default()
            };
            println!("item account={} group={}", get(&acct), get(&grp));
        }
    }
    std::process::ExitCode::SUCCESS
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("riffle-keychain-probe is macOS only");
}
