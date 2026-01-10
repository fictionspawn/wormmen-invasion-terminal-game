mod groundfloor;
use crate::groundfloor::ground_floor;
mod firstfloor;
use crate::firstfloor::{first_floor};
mod basement;
use crate::basement::{basement};
mod wormman;
use crate::wormman::{wormman_move, window_wormman};
mod ladderupdown;
use crate::ladderupdown::{ladder_up_down, climb_lamp};
mod attic;
use crate::attic::attic;
mod secretroom;
use crate::secretroom::secret_room;
mod sewers;
use crate::sewers::sewers;

extern crate termios;
use std::io;
use std::io::Read;
use std::io::Write;
use termios::{Termios, TCSANOW, ECHO, ICANON, tcsetattr};
use std::time::{Duration, SystemTime};

use ascii_table::{AsciiTable};
extern crate termion;

use termion::{clear, cursor};

use std::fmt::Display;


// Defining structs for different game mechanics
// Hero movements
pub struct MoveChar {
    x: i32,
    y: i32,   
    story_text: String,
    ladder_up: bool,
    ladder_down: bool,
    sewer_stepcount: u32,
    step_count: u32,
    lamp_moving: bool,
    lamp_moving_a: bool,
}

//Wormman movements
pub struct MoveWormman {
    wormman_init: bool,
    wormman_right: bool,
    wormman: bool,
    x: i32,
    y: i32,
    wkill: i32,
    wormman_killed: bool,
}

//Item manager
pub struct Item {
    inventory: Vec<String>,
    lantern_picked_up: bool,
    key_picked_up: bool,
    blade_taken: bool,
    mask_picked_up: bool,
}

//Defining them all in one gamestate struct
pub struct GameState {
    pub move_char: MoveChar,
    pub item: Item,
    pub death: bool,
    pub death_spoken: bool,
    pub move_wormman: MoveWormman,
    pub window_wormman: MoveWormman,
} 

impl GameState {
    pub fn new() -> Self {
        GameState {
            move_char: MoveChar {
                x: 0,
                y: 0,
                story_text: format!("You wake up in a dark dungeon. There's a brick wall to your{}\na left, ladder to your right, and a dim glow beyond the ladder.", clear::UntilNewline),
                ladder_up: false,
                ladder_down: false,
                sewer_stepcount: 0,
                step_count: 0,
                lamp_moving: false,
                lamp_moving_a: false,
            },
            item: Item {
                inventory: Vec::new(),
                lantern_picked_up: false, 
                key_picked_up: false,
                blade_taken: false,
                mask_picked_up: false,
            },
            death: false,
            death_spoken: false,
            move_wormman: MoveWormman {
                wormman_init: true,
                wormman_right: false,
                wormman: true,
                x: 10,
                y: 1,
                wkill: 11,
                wormman_killed: false,
            },
            window_wormman: MoveWormman {
                wormman_init: false,
                wormman_right: false,
                wormman: false,
                x: 12,
                y: 3,
                wkill: 11,
                wormman_killed: false,
            },
        }
    }
}

/*
pub fn intro() { 
    println!("\nWelcome to WormmenInvasion! \n\nYou are at the ground floor. There's a brick wall to your left. \nThere's a ladder in sight, and a dim glow beyond the ladder. \n\nMove your character with wasd. Press e for actions, i for inventory, h for help and x to exit the game.\n");
}
*/
pub fn play_game() {
    let mut state = GameState::new();

    let ascii_table = AsciiTable::default();

    let game: bool = true;

    //Wormman movement speed.
    let mut last_wormman_update = SystemTime::now();
    let wormman_interval = Duration::from_millis(500);

    while game {

        let data: Vec<Vec<&dyn Display>> = vec![
            vec![&"Hero:",&state.move_char.x, &state.move_char.y],
            if (state.move_char.y == 1 || (state.move_char.x == 5 && state.move_char.y == 0) || (state.move_char.y == 2 && (state.move_char.x >= 9 && state.move_char.x <= 15))) && state.move_wormman.wormman {
                vec![&"Wormman:", &state.move_wormman.x, &state.move_wormman.y]
            } else if state.window_wormman.wormman {
                vec![&"Wormman:", &state.window_wormman.x, &state.window_wormman.y]
            } else {
                vec![&"Safe"]
            },
        ];

        let s = ascii_table.format(data.clone())
            .replace("\n", &format!("{}\n", clear::UntilNewline));
        
        print!("{}{}", cursor::Hide, cursor::Goto(1, 1));
        println!("Welcome to WormmenInvasion!{} \nWormmen Invasion is a coordinate-based platform game.{}\nMove your character with wasd. Press e for actions,{}\ni for inventory, h for help and x to exit the game.{}\n {}", clear::UntilNewline, clear::UntilNewline, clear::UntilNewline, clear::UntilNewline, clear::UntilNewline);
        print!("{} {} {}", s, state.move_char.story_text,  clear::AfterCursor);

 
        //Game contol, keydown movement
        let stdin = 0;
        let termios = Termios::from_fd(stdin).unwrap();
        let mut new_termios = termios.clone();
        new_termios.c_lflag &= !(ICANON | ECHO);
        
        new_termios.c_cc[termios::VMIN] = 0; //non-blocking
        new_termios.c_cc[termios::VTIME] = 0;

        tcsetattr(stdin, TCSANOW, &mut new_termios).unwrap();

        let stdout = io::stdout();
        let mut reader = io::stdin();
        let mut buffer = [0;1];

        stdout.lock().flush().unwrap();
        reader.read(&mut buffer).unwrap_or(0);
        tcsetattr(stdin, TCSANOW, &termios).unwrap();

        let last = state.move_char.x;
        state.move_char.step_count += 1;
        
        const A: [u8; 1] = [97];
        const D: [u8; 1] = [100];
        const I: [u8; 1] = [105];
        const H: [u8; 1] = [104];
        const X: [u8; 1] = [120];
        const Q: [u8; 1] = [113];
        const E: [u8; 1] = [101];

        //Wormman movement speed
        if last_wormman_update.elapsed().unwrap_or(Duration::from_secs(0)) >= wormman_interval {
            wormman_move(&mut state, buffer);
            window_wormman(&mut state, buffer);
            last_wormman_update = SystemTime::now();
            if state.move_char.y == 2 {
                if state.move_char.x >= 11 && state.move_char.x <= 14 {
                    if state.move_char.lamp_moving == false {
                        state.move_char.lamp_moving_a = true;
                        state.move_char.x = 10;
                    } else {
                        state.move_char.x = 16;
                        state.move_char.story_text = "You jump off the lamp and through the window in the wall. You fall on the floor in a dark room.".to_string(); 
                        state.move_char.lamp_moving = false;
                        state.move_char.lamp_moving_a = false;
                    }
                }
                if state.move_char.x == 9 {
                    if state.move_char.lamp_moving_a {
                        state.move_char.lamp_moving = true;
                        state.move_char.x = 10;
                    } else {
                        state.move_char.x = 10;
                    }
                }
            }
        }
      
        //get help
        if buffer == H {
            state.move_char.story_text = "Wormmen Invasion is a text based 2D platformer.\nMove your character using wasd. Press e for actions,\ni for inventory, h for help, x to exit the game and q to check for nearby wormmen.".to_string();
        }
        if buffer == [119] {
            state.move_wormman.wormman_killed = false;
        }
        if buffer == [115] {
            state.move_wormman.wormman_killed = false;
        }
        if buffer == A {
            state.move_char.x -= 1;
            state.move_char.story_text = "".to_string();
            state.move_wormman.wormman_killed = false;
         }
        if buffer == D {
            state.move_char.x += 1;
            state.move_char.story_text = "".to_string();
            state.move_wormman.wormman_killed = false;
              } 
        if buffer == Q {
              }
        if buffer == E {
            if state.item.inventory.contains(&"Blade".to_string()) {
            if state.window_wormman.wormman {
                if state.window_wormman.wkill == state.move_char.x + 1 && state.move_char.y == 3 {
                    state.move_char.story_text = "You stab the wormman in the chest. Dark red blood pumps out. The wormman falls over, gasping for air. It dies.".to_string();
                    state.window_wormman.wormman = false;
                }
            } else if state.move_wormman.wormman {
                if ((state.move_wormman.wkill == state.move_char.x - 1 && state.move_wormman.wormman_right) || (state.move_wormman.wkill == state.move_char.x + 1 && state.move_wormman.wormman_right == false)) && state.move_char.y == 1 {
                    state.move_char.story_text = "You stab the wormman in the troath. Drewling dark blood it falls over on the stone floor and dies.".to_string();
                    state.move_wormman.wormman = false;
                    state.move_wormman.wormman_killed = true;
                }
                }
            }
        }
        
        if state.death {
            if state.death_spoken {
                break;
            } else {
                state.death_spoken = true;
            }
        }
       if !state.move_wormman.wormman_killed { 
        let location = state.move_char.y;
    if buffer != [0] {
        match location { 
              0 => ground_floor(&mut state, buffer),
              1 =>  first_floor(&mut state, buffer),
              -1 =>  basement(&mut state, buffer, last),
              2 =>  if state.move_char.x >= 14 { 
                    secret_room(&mut state, buffer);
              } else {
                  climb_lamp(&mut state, buffer);
              },
              -2 =>  sewers(&mut state, buffer),
              3 =>  attic(&mut state, buffer),
              _ => {},
        }
        ladder_up_down(&mut state, buffer);
    }
       }

        if buffer == X {
            break
        }
        if buffer == I {
            state.move_char.story_text = format!("Inventory: {:?}", state.item.inventory);
        }
    }
}


