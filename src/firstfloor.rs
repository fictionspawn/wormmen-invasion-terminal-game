use crate::GameState;
use crate::ladderupdown::staircase_down;

pub fn first_floor(state: &mut GameState, buffer: [u8; 1]) {
    match state.move_char.x {
        5 => if buffer != [115] {
            state.move_char.ladder_down = true;
        } else {
            state.move_char.ladder_up = true;
        },
        4 | 6 => state.move_char.ladder_down = false,
        0 => if buffer == [115] {
                 staircase_down(state);
             } else {
                println!("Stone stairs lead down into darkness.")
        },
        n if n < -2 => {
            println!("You've reaches the wall");
            state.move_char.x = -3;
        },
        n if n > 13 =>  {
            println!("You've reached a wall. There's a window further up. You can't reach it.");
            state.move_char.x = 14;
        },
        10 => if buffer == [119] {
            let something: &str;
            if state.move_wormman.wormman {
                something = "\nThe wormman crawls around on the floor below. He seems to have forgotten all about you.";
            } else {
                something = "";
            }
            println!("You step on the table, jump up and hang on to the lamp.{}", something);
            state.move_char.y = 2;
        } else {
            println!("There's a table section with some chairs.\nA lamp is hanging in a chain from the ceiling.");
        }
        _ => (),
    }
}

