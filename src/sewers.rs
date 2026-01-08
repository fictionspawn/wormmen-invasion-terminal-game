use crate::GameState;

pub fn sewers(state: &mut GameState, buffer: [u8; 1]) {
    state.move_char.sewer_stepcount += 1;
        if !state.item.inventory.contains(&"Mask".to_string()) {
    match state.move_char.sewer_stepcount {
            10 => state.move_char.story_text = "The gases from the stinking water are making you dizzy.".to_string(),
        15 => state.move_char.story_text = "You stumble in the dirty water. Gasping for air, you swallow a lot.".to_string(),
        17 => {
             state.move_char.story_text = "The smell is taking over. The tunnel starts spinning faster.\nYou fall face down in the sewers with no one to save you.\n".to_string();
            state.death = true;
    },
    _ => (),
        }
    } else {
        match state.move_char.x {
            n if n >= 20 =>  {
                state.move_char.story_text = "A barred hole in the end of the hall goes down into deep darkness.".to_string();
                state.move_char.x = 20;
            },
            n if n <= -20 => {
                state.move_char.x = -20;
                state.move_char.story_text = "There's a wall to your left. A ladder going up.".to_string();
            },

            _ => (),
        }
        if buffer == [119] {
            state.move_char.story_text = "You climb up the ladder, and reach fresh air. Congratulations, you've escaped the dungeon!".to_string();
            state.death = true;
        }
    }
}
