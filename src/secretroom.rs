use crate::GameState;

pub fn secret_room(state:&mut GameState, buffer: [u8;1]) {
    match state.move_char.x {
        14 => {
           state.move_char.story_text = "You broke the window when you fell in. Lucky you didn't cut yourself. Press 'E' to climb through.".to_string();
           state.move_char.x = 15;
       },
       15 => if buffer == [101] {
           state.move_char.story_text = "You climb out of the broken window, and drop yourself down on the ground.".to_string();
           state.move_char.y = 1;
           state.move_char.x = 14;
       }
        17 => {
            if !state.item.mask_picked_up {
               state.move_char.story_text = "There's a strange mask on the floor.".to_string();
               if buffer == [101] {
                   state.move_char.story_text = "You picked up the mask. It has a glass window over the eyes, and a strange box by the mouth and nose.".to_string();
                   state.item.inventory.push("Mask".to_string());
                   state.item.mask_picked_up = true;
               }
            }
        }
      n if n > 18 => {
               state.move_char.x = 19;
               state.move_char.story_text = "You've reached a wall".to_string();
           },
           _ => (),
    }
}
