mod groundfloor;
use crate::groundfloor::ground_floor;
mod firstfloor;
use crate::firstfloor::{first_floor};
mod basement;
use crate::basement::{basement, sewers};
mod wormman;
use crate::wormman::{wormman_move, window_wormman, wormman_move_seconds};
mod ladderupdown;
use crate::ladderupdown::{ladder_up_down, climb_lamp};
mod attic;
use crate::attic::attic;

extern crate termios;
use std::io;
use std::io::Read;
use std::io::Write;
use termios::{Termios, TCSANOW, ECHO, ICANON, tcsetattr};
use std::time::{Duration, SystemTime};
use std::thread;

// Defining structs for different game mechanics
// Hero movements
pub struct MoveChar {
    x: i32,
    y: i32,   
    ladder_up: bool,
    ladder_down: bool,
    sewer_stepcount: u32,
    step_count: u32,
}

//Wormman movements
pub struct MoveWormman {
    wormman_init: bool,
    wormman_right: bool,
    wormman: bool,
    x: i32,
    y: i32,
    wkill: i32,
}

//Item manager
pub struct Item {
    inventory: Vec<String>,
    lantern_picked_up: bool,
    key_picked_up: bool,
    blade_taken: bool,
}

//Defining them all in one gamestate struct
pub struct GameState {
    pub move_char: MoveChar,
    pub item: Item,
    pub death: bool,
    pub move_wormman: MoveWormman,
    pub window_wormman: MoveWormman,
} 

impl GameState {
    pub fn new() -> Self {
        GameState {
            move_char: MoveChar {
                x: 0,
                y: 0,
                ladder_up: false,
                ladder_down: false,
                sewer_stepcount: 0,
                step_count: 0,
            },
            item: Item {
                inventory: Vec::new(),
                lantern_picked_up: false, 
                key_picked_up: false,
                blade_taken: false,
            },
            death: false,
            move_wormman: MoveWormman {
                wormman_init: true,
                wormman_right: false,
                wormman: true,
                x: 10,
                y: 1,
                wkill: 11,
            },
            window_wormman: MoveWormman {
                wormman_init: false,
                wormman_right: false,
                wormman: false,
                x: 12,
                y: 3,
                wkill: 11,
            },
        }
    }
}


pub fn intro() { 
    println!("\nWelcome to WormmenInvasion! \n\nYou are at the ground floor. There's a brick wall to your left. \nThere's a ladder in sight, and a dim glow beyond the ladder. \n\nMove your character with wasd. Press e for actions, i for inventory, h for help and x to exit the game.\n");
}

pub fn play_game() {
    let mut state = GameState::new();

    let game:bool = true;
    let timer = Duration::from_secs(2);
    let mut last_wormman_update = SystemTime::now();
    let wormman_interval = Duration::from_secs(1);

    while game {
  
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

        if last_wormman_update.elapsed().unwrap_or(Duration::from_secs(0)) >= wormman_interval {
            wormman_move(&mut state, buffer);
            window_wormman(&mut state, buffer);
            last_wormman_update = SystemTime::now();
        /*    if state.move_char.y == 1 || (state.move_char.x == 5 && state.move_char.y == 0) || state.move_char.y == 2  || (state.move_char.y == 3 && state.move_char.x == 10) {
                if state.move_wormman.wormman {
                    println!("Wormman: {}, {}", state.move_wormman.x, state.move_wormman.y);
                }
            }*/
        }

          //print coordinates of hero and wormmen
        /*if buffer != [0] {
            wormman_move(&mut state, buffer);
            println!("Hero: {} , {}", state.move_char.x, state.move_char.y);
            if state.move_char.y == 1 || (state.move_char.x == 5 && state.move_char.y == 0) || state.move_char.y == 2  || (state.move_char.y == 3 && state.move_char.x == 10) {
                if state.move_wormman.wormman {
                    println!("Wormman: {}, {}", state.move_wormman.x, state.move_wormman.y);
                }
            }
            window_wormman(&mut state, buffer);
    }*/
//TODO: Add a look-around key
        if buffer == H {
            println!("Wormmen Invasion is a text based 2D platformer.\nMove your character using wasd. Press e for actions,\ni for inventory, h for help and x to exit the game. Any other key checks nearby movements.");
        }
        if buffer == I {
            println!("Inventory: {:?}", state.item.inventory);
        }
        if buffer == A {
            state.move_char.x -= 1;
            wormman_move(&mut state, buffer);
            println!("Hero: {} , {}", state.move_char.x, state.move_char.y);
            if state.move_char.y == 1 || (state.move_char.x == 5 && state.move_char.y == 0) || state.move_char.y == 2  || (state.move_char.y == 3 && state.move_char.x == 10) {
                if state.move_wormman.wormman {
                    println!("Wormman: {}, {}", state.move_wormman.x, state.move_wormman.y);
                }
            }
            window_wormman(&mut state, buffer);
        }
        if buffer == D {
            state.move_char.x += 1;
            wormman_move(&mut state, buffer);
            println!("Hero: {}, {}", state.move_char.x, state.move_char.y);
            if state.move_char.y == 1 || (state.move_char.x == 5 && state.move_char.y == 0) || state.move_char.y == 2  || (state.move_char.y == 3 && state.move_char.x == 10) {
                if state.move_wormman.wormman {
                    println!("Wormman: {}, {}", state.move_wormman.x, state.move_wormman.y);
                }
            }
            window_wormman(&mut state, buffer);
        } 
        if buffer == Q {
            println!("Hero: {}, {}", state.move_char.x, state.move_char.y);
            if (state.move_char.y == 0 && state.move_char.x == 5) || (state.move_char.y == 1) || state.move_char.y == 2 {
                println!("Wormman: {}, {}", state.move_wormman.x, state.move_wormman.y);
            }
        }
        
        if state.death {
            break;
        }
        
        let location = state.move_char.y;
    if buffer != [0] {
        match location { 
              0 => ground_floor(&mut state, buffer),
              1 =>  first_floor(&mut state, buffer),
              -1 =>  basement(&mut state, buffer, last),
              2 =>  climb_lamp(&mut state, buffer),
              -2 =>  sewers(&mut state),
              3 =>  attic(&mut state, buffer),
              _ => {},
        }
        ladder_up_down(&mut state, buffer);
    }

      //  println!("Step count: {}", state.move_char.step_count);

        if buffer == X {
            break
        }
    }
}


