use std::io::{self, Write, stdout};
use std::process::exit;
// Используем стандартный модуль ввода-вывода
use crossterm::terminal::{enable_raw_mode, disable_raw_mode, Clear, ClearType};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use std::time::Duration;
use crossterm::{execute, cursor::{MoveTo, Hide, Show}};
use std::collections::VecDeque;
use rand::Rng;

fn get_map() -> Vec<Vec<char>> {
    let map = include_str!("../map.txt");
    let mut res = Vec::new();
    for line in map.lines() {
        let a = Vec::from_iter(line.chars());
        res.push(a);
    };
    res
}
fn print_map(map: &Vec<Vec<char>>) {
    for line in map {
        for &c in line {
            if c == '0' { print!(" "); }
            else if c == '1' { print!("#"); }
            else {print!("$");}
        }
        print!("\n");
    }
}
fn generate_point(map : &mut Vec<Vec<char>>){
    let map_len = (map.len() - 2, map[0].len() - 2);
    let mut rng = rand::thread_rng();
    let point = (rng.gen_range(2 .. map_len.0), rng.gen_range(2 .. map_len.1));
    map[point.0][point.1] = '$';
}

fn ate_point(player : &mut VecDeque<(usize, usize)>){
    player.push_back(*player.back().unwrap());
}
fn move_player_up(map: &mut Vec<Vec<char>>, player : &mut  VecDeque<(usize,usize)>) {
    match {player.front()} {
        Some(old_head) => {
            let new_head = (old_head.0 - 1, old_head.1);
            if map[old_head.0 - 1][old_head.1] == '0' {
                player.push_front(new_head);
                map[new_head.0][new_head.1] = 'X';
                match  {player.pop_back()}{
                    Some(tail) => {map[tail.0][tail.1] = '0';},
                    _ => { exit(0); }
                }
                print_map(&map);

            }else if map[old_head.0 - 1][old_head.1] == '$'{
                ate_point(player);
                player.push_front(new_head);
                map[new_head.0][new_head.1] = 'X';

            }else {
                println!("GAME OVER {:?}",old_head );
            }

        },
        None => exit(0),
    }



}
fn move_player_down(map: &mut Vec<Vec<char>>, player : &mut  VecDeque<(usize,usize)>) {
    match {player.front()} {
        Some(old_head) => {

            let new_head = (old_head.0 + 1, old_head.1);
            if map[old_head.0 + 1][old_head.1] != '0' {
                println!("GAME OVER {:?}",old_head );
            }else {
                player.push_front(new_head);
                map[new_head.0][new_head.1] = 'X';
                match  {player.pop_back()}{
                    Some(tail) => {map[tail.0][tail.1] = '0';},
                    _ => { exit(0); }
                }
                print_map(&map);

            }

        },
        None => exit(0),
    }
}
fn move_player_left(map: &mut Vec<Vec<char>>, player : &mut  VecDeque<(usize,usize)>) {
    match {player.front()} {
        Some(old_head) => {

            let new_head = (old_head.0, old_head.1 - 1);
            if map[old_head.0][old_head.1 - 1] != '0' {
                println!("GAME OVER {:?}",old_head );
            }else {
                player.push_front(new_head);
                map[new_head.0][new_head.1] = 'X';
                match  {player.pop_back()}{
                    Some(tail) => {map[tail.0][tail.1] = '0';},
                    _ => { exit(0); }
                }
                print_map(&map);

            }

        },
        None => exit(0),
    }
}
fn move_player_right(map: &mut Vec<Vec<char>>, player : &mut  VecDeque<(usize,usize)>) {
    match {player.front()} {
        Some(old_head) => {

            let new_head = (old_head.0, old_head.1 + 1);
            if map[old_head.0][old_head.1 + 1] != '0' {
                println!("GAME OVER {:?}",old_head );
            }else {
                player.push_front(new_head);
                map[new_head.0][new_head.1] = 'X';
                match  {player.pop_back()}{
                    Some(tail) => {map[tail.0][tail.1] = '0';},
                    _ => { exit(0); }
                }
                print_map(&map);

            }

        },
        None => exit(0),
    }
}
fn main() -> io::Result<()> {
    let mut map = get_map();
    println!("{:#?}", map[1]);
    let  player : (usize, usize)  = (6, 4);
    let body = (7, 4);
    let mut snake: VecDeque<(usize, usize)> = VecDeque::new();
    snake.push_back(player);
    snake.push_back(body);
    enable_raw_mode();
    let mut stdoutt = io::stdout();
    loop {

    if event::poll(Duration::from_millis(100))? {
        if let Event::Key(key_event) = event::read()? {
            if key_event.kind == KeyEventKind::Press{
                let mut is_apple = false;
                for line in map.clone(){
                    for c in line {
                        if c == '$'{
                            is_apple = true;
                        }
                    }
                }
                if is_apple != true {
                    generate_point(&mut map);
                }
                match key_event.code {
                KeyCode::Char('q') => break,
                KeyCode::Char('h') => {
                    execute!(stdoutt,MoveTo(0, 0), Clear(ClearType::All))?;
                    print_map(&map);
                    stdoutt.flush()?;
                },
                KeyCode::Char('w') => {
                    execute!(stdout(), MoveTo(0, 0))?;

                    move_player_up(&mut map, &mut snake);
                    stdout().flush()?;
                },
                KeyCode::Char('s') => {
                    execute!(stdout(), MoveTo(0, 0))?;
                    move_player_down(&mut map, &mut snake);
                    stdout().flush()?;
                },
                KeyCode::Char('d') => {
                    execute!(stdout(), MoveTo(0, 0))?;
                    move_player_right(&mut map, &mut snake);
                    stdout().flush()?;
                },
                KeyCode::Char('a') => {
                    execute!(stdout(), MoveTo(0, 0))?;
                    move_player_left(&mut map, &mut snake);
                    stdout().flush()?;
                },
                _ => {}
            }
            }
        }
    }

    }
    disable_raw_mode()?;
    Ok(())
}