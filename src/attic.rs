use crate::GameState;

pub fn attic(state: &mut GameState, buffer: [u8; 1]) {
    match state.move_char.x {
            10 => if buffer == [115] {
                        state.move_char.y = 2;
                        state.move_char.story_text = "You climb down the lamp chain. You stop by its crown.".to_string();
                } else {
                    let something: &str;
                    if state.move_wormman.wormman {
                        something = "A wormman is crawling around down there.";
                    } else {
                        something = "";
                    }
                   state.move_char.story_text = format!("There's a chain lamp going down to the floor below. {}", something);
                },
                n if n <= 5 => {
                state.move_char.x = 5;
                if buffer == [101] && !state.item.blade_taken {
                    state.move_char.story_text = "You touch the man's shoulder, to see if he needs help.\nHe coughs. \"Be care...ful. Take this dagger..\" \nHe dies. You take the blade.".to_string();
                    state.item.blade_taken = true;
                    state.item.inventory.push("Blade".to_string());
                } else if !state.item.blade_taken {
                    state.move_char.story_text = "The man stares into nothingness. He seems to be alive.".to_string();
                    state.move_char.x = 5;
                } else {
                    state.move_char.story_text = "What a horrible fate...".to_string();
            }
        },
        n if n >= 17 => {
        state.move_char.x = 17;
        state.move_char.story_text = "You've reached a wooden wall. You can hear wormmen on the other side, fighting among themselves.".to_string();
        },
        _ => (),
    }
}

