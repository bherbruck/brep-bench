//! The dumbbell plate, two 10 × 10 squares joined by a neck 4 long and 2 wide, extruded 6 along
//! +z, shelled inward to a wall 1.5 thick, open at its top: the wall every point within 1.5 of
//! the plate's other faces, so it is the kernel's shell with the moved faces joined by rounds
//! where they part (`shell_rounded`): at the neck's mouth the moved walls part at the concave
//! edges x = 10 and x = 14, y = 4 and 6, and the round there is the cylinder of radius 1.5
//! about each edge. The neck, narrower than twice the wall, is left solid.
use crate::bench::{face_through, polygon};
use crate::shared::shell::shell_rounded;
use crate::Refusal;
use solidcore_ops::sweep::{extrude, DraftCorner};
use solidcore_ops::Body;

pub fn build() -> Result<Body, Refusal> {
    let outline = polygon(&[
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [10.0, 4.0, 0.0],
        [14.0, 4.0, 0.0],
        [14.0, 0.0, 0.0],
        [24.0, 0.0, 0.0],
        [24.0, 10.0, 0.0],
        [14.0, 10.0, 0.0],
        [14.0, 6.0, 0.0],
        [10.0, 6.0, 0.0],
        [10.0, 10.0, 0.0],
        [0.0, 10.0, 0.0],
    ]);
    let plate = extrude(&outline, [0.0, 0.0, 1.0], 6.0, 0.0, DraftCorner::default(), true)?;
    let top = face_through(&plate, [5.0, 5.0, 6.0])?;
    shell_rounded(&plate, &[top], -1.5)
}
