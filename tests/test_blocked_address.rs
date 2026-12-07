#![allow(unused)]
use name_sayer::{BlockedAddress, Error, Result};
use pretty_assertions::assert_eq;


#[test]
fn test_blocked_address_without_dot_wildcard() -> Result<()> {
    let hotjar = BlockedAddress::new("hotjar.com")?;
    assert_eq!(hotjar.matches_address("www.hotjar.com")?, true);
    assert_eq!(hotjar.matches_address(".hotjar.com")?, true);
    assert_eq!(hotjar.matches_address("hotjar.com")?, true);
    Ok(())
}

#[test]
fn test_blocked_address_with_prefix_dot_wildcard() -> Result<()> {
    let hotjar = BlockedAddress::new("*.hotjar.com")?;
    assert_eq!(hotjar.matches_address("www.hotjar.com")?, true);
    assert_eq!(hotjar.matches_address(".hotjar.com")?, true);
    assert_eq!(hotjar.matches_address("hotjar.com")?, true);
    Ok(())
}
#[test]
fn test_blocked_address_with_prefix_wildcard() -> Result<()> {
    let hotjar = BlockedAddress::new("*hotjar.com")?;
    assert_eq!(hotjar.matches_address("www.hotjar.com")?, true);
    assert_eq!(hotjar.matches_address(".hotjar.com")?, true);
    assert_eq!(hotjar.matches_address("hotjar.com")?, true);
    Ok(())
}
#[test]
fn test_blocked_address_with_prefix_wildcard_and_suffix_wildcard() -> Result<()> {
    let hotjar = BlockedAddress::new("*hotjar*")?;
    assert_eq!(hotjar.matches_address("www.hotjar.com")?, true);
    assert_eq!(hotjar.matches_address(".hotjar.com")?, true);
    assert_eq!(hotjar.matches_address("hotjar.com")?, true);
    Ok(())
}
#[test]
fn test_blocked_address_with_prefix_and_suffix_wildcard_and_dot() -> Result<()> {
    let hotjar = BlockedAddress::new("*.hotjar*.")?;
    assert_eq!(hotjar.matches_address("www.hotjar.com")?, true);
    assert_eq!(hotjar.matches_address(".hotjar.com")?, true);
    assert_eq!(hotjar.matches_address("hotjar.com")?, true);
    Ok(())
}

// #[test]
// fn test_blocked_address_with_prefix_and_suffix_dot_wildcard() -> Result<()> {
//     let hotjar = BlockedAddress::new("*.hotjar.*")?;
//     assert_eq!(hotjar.matches_address("www.hotjar.com")?, false);
//     assert_eq!(hotjar.matches_address(".hotjar.com")?, true);
//     assert_eq!(hotjar.matches_address("hotjar.com")?, true);
//     Ok(())
// }
// #[test]
// fn test_blocked_address_with_suffix_dot_wildcard() -> Result<()> {
//     let hotjar = BlockedAddress::new("hotjar.*")?;
//     assert_eq!(hotjar.matches_address("www.hotjar.com")?, false);
//     assert_eq!(hotjar.matches_address(".hotjar.com")?, true);
//     assert_eq!(hotjar.matches_address("hotjar.com")?, true);
//     Ok(())
// }
//
//
// /////////////////////////////////////////////////////////////////////
// //                             TO-DO                               //
// /////////////////////////////////////////////////////////////////////
// // #[test]
// // fn test_blocked_address_with_prefix_wildcard() -> Result<()> {
// //     let hotjar = BlockedAddress::new("*hotjar.com")?;
// //     assert_eq!(hotjar.matches_address("www.hotjar.com")?, true);
// //     assert_eq!(hotjar.matches_address(".hotjar.com")?, true);
// //     assert_eq!(hotjar.matches_address("hotjar.com")?, true);
// //     Ok(())
// // }
//
// // #[test]
// // fn test_blocked_address_with_prefix_and_suffix_wildcard() -> Result<()> {
// //     let hotjar = BlockedAddress::new("*hotjar*")?;
// //     assert_eq!(hotjar.matches_address("www.hotjar.com")?, false);
// //     assert_eq!(hotjar.matches_address(".hotjar.com")?, true);
// //     assert_eq!(hotjar.matches_address("hotjar.com")?, true);
// //     Ok(())
// // }
// // #[test]
// // fn test_blocked_address_with_suffix_wildcard() -> Result<()> {
// //     let hotjar = BlockedAddress::new("hotjar*")?;
// //     assert_eq!(hotjar.matches_address("www.hotjar.com")?, false);
// //     assert_eq!(hotjar.matches_address(".hotjar.com")?, true);
// //     assert_eq!(hotjar.matches_address("hotjar.com")?, true);
// //     Ok(())
// // }
