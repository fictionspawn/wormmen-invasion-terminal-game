use crate::{GameState};

pub fn ground_floor(state: &mut GameState, buffer: [u8; 1]) {
        match state.move_char.x {
            5 => state.move_char.ladder_up = true,
            n if n < 1 => { 
                state.move_char.story_text = "There's a solid brick wall to your left".to_string();
                state.move_char.x = 1;
            },
            n if n > 13 => if state.item.inventory.contains(&"Dungeon Key".to_string()) {
                state.move_char.story_text = "Congratulations! You escaped the dungeon!".to_string();
                state.death = true;
                state.move_char.x = 14;
            }
            else { 
                state.move_char.story_text = "You reach a locked door".to_string();
                state.move_char.x = 14;
            }, 
            4 | 6 => state.move_char.ladder_up = false,
            10 => if state.item.lantern_picked_up == false {
                if buffer == [101] {
                    state.item.inventory.push("Lantern".to_string());
                    state.item.lantern_picked_up = true;
                    state.move_char.story_text = "You Picked up the lantern".to_string();
                } else {
                    state.move_char.story_text = "There's a body on the ground. He or she, it's hard to tell from all the gore, holds a lantern.\nPress \"e\" to pick it up.".to_string();
                } 
            } else { 
                state.move_char.story_text = "There's a body on the ground. It looks like it has been eaten by something.".to_string();
            }
            _ => (),
        }
}

