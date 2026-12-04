//! The committed plan in the README is what `render_plan -- builtin`
//! draws today.

// The example's `main` and its other houses are not used here.
#[path = "../examples/render_plan.rs"]
#[allow(dead_code)]
mod render_plan;

/// After a deliberate change to the drawing, regenerate the file with
/// `cargo run -p vim-design-arrangement --example render_plan -- builtin
/// crates/vim-design-arrangement/docs/two-storey-house.svg`
/// from the workspace root, and look at it before committing.
#[test]
fn the_builtin_plan_equals_the_committed_svg() {
    let committed = include_str!("../docs/two-storey-house.svg");
    assert!(
        render_plan::builtin() == committed,
        "docs/two-storey-house.svg is stale: regenerate it (see this test's doc)"
    );
}
