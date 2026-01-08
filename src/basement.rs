use crate::{GameState};
use crate::ladderupdown::staircase_up;

pub fn basement(state: &mut GameState, buffer: [u8; 1], last: i32) {
    match state.move_char.x {
        4 => {
            state.move_char.story_text = "The hole is deep and dark, but small.\nYou can step over or go down.".to_string();
            if buffer == [115] {
                if state.item.inventory.contains(&"Mask".to_string()) {
                    state.move_char.story_text = "You jump into the hole, and land in the sewers. The stench is unbearable, making it hard to breath. You put the strange mask on. It helps a little".to_string();
                } else {
                state.move_char.story_text = "You jump into the hole, and land in the sewers.\nThe stench is unbearable, making it hard to breath.".to_string(); 
                }
                state.move_char.y = -2;
        }
    },
        5 => if !state.item.key_picked_up { 
                state.move_char.story_text = "There's a key on the ground.".to_string();
                if buffer == [101] {
                    state.item.inventory.push("Dungeon Key".to_string());
                    state.move_char.story_text = "You picked up the key".to_string();
                    state.item.key_picked_up = true;
                }
            },
        n if n > 7 => {
            state.move_char.story_text = "You've reached the wall. The natural rock indicates you are under ground.".to_string();
            state.move_char.x = 8;
        },
        2 => {
            let something: &str;
            if state.move_wormman.x < 5 && state.move_wormman.wormman {
                something = "You hear the wormman crawl around up there.";
            } else {
                something = "";
            }
            if buffer == [119] {
                staircase_up(state);
            } else {    
                state.move_char.story_text = format!("There's a staircase going up. {}", something);
            }
        },
        -6 => {
            if last == -5 {
                state.move_char.story_text = "The sounds from the darkness are getting closer.".to_string();
            }
        },
        -12 => if last == -11 {
            state.move_char.story_text = "Something moves in the shadows.".to_string();
        },
        -15 => {
        state.move_char.story_text = "Wormmen fall down from the ceiling, grab you from the darkness, crawl at you on the ground.\nYou die in terror as slimy mouths devour you.\n".to_string();
        state.death = true;
        },
        _ => (),
    }
}


