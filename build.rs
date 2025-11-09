use ros_msgs_include::ros_msgs_include;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // Find the generated rust message crate (based on this crate's name) and
    // generate a `shim.rs` file that the main lib.rs includes.
    ros_msgs_include!();
}