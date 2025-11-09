include!(concat!(env!("OUT_DIR"), "/shim.rs"));

// Just be explicit here; everything generated will be re-exported.
// Look at me, I am sam_test_msgs now.
pub use sam_test_msgs::*;
