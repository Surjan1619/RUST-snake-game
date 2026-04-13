use std::io::{self, Write, stdout};
use std::process::exit;
// Используем стандартный модуль ввода-вывода
use crossterm::terminal::{enable_raw_mode, disable_raw_mode, Clear, ClearType};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use std::time::Duration;
use crossterm::{execute, cursor::{MoveTo, Hide, Show}};
use std::collections::VecDeque;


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
        for c in line {
            print!("{}", c);
        }
        print!("\n");
    }
}
fn move_player (map: &mut Vec<Vec<char>>, player : &mut Vec<(usize, usize)>, new_dir : (usize, usize)) {

}
fn move_player_up(map: &mut Vec<Vec<char>>, player : &mut Vec<(usize, usize)>) {


    // if map[player.0 - 1][player.1] == '0' {
    //     map[player.0][player.1] = '0';
    //     player.0 -= 1;
    //     map[player.0][player.1] = 'X';
    //     print_map(&map);
    //
    // }else {
    //     println!("{:?}", player);
    //     println!("GAME OVER");
    // }
}
fn move_player_down(map: &mut Vec<Vec<char>>, player : &mut(usize, usize)) {
    if map[player.0 + 1][player.1] == '0' {
        map[player.0][player.1] = '0';
        player.0 += 1;
        map[player.0][player.1] = 'X';
        print_map(&map);
    }else {
        println!("{:?}", player);
        println!("GAME OVER");
    }
}
fn move_player_left(map: &mut Vec<Vec<char>>, player : &mut(usize, usize)) {
    if map[player.0][player.1 - 1] == '0' {
        map[player.0][player.1] = '0';
        player.1 -= 1;
        map[player.0][player.1] = 'X';
        print_map(&map);
    }else {
        println!("{:?}", player);
        println!("GAME OVER");
    }
}
fn move_player_right(map: &mut Vec<Vec<char>>, player : &mut(usize, usize)) {
    if map[player.0][player.1 + 1] == '0' {
        map[player.0][player.1] = '0';
        player.1 += 1;
        map[player.0][player.1] = 'X';
        print_map(&map);
    }else {
        println!("{:?}", player);
        println!("GAME OVER");
    }
}
fn main() -> io::Result<()> {
    let mut map = get_map();
    println!("{:#?}", map[1]);
    let mut player : (usize, usize)  = (6, 4);
    let mut snake: VecDeque<(usize, usize)> = VecDeque::new();
    snake.push_back(player);
    enable_raw_mode();
    let mut stdoutt = io::stdout();
    loop {

    if event::poll(Duration::from_millis(100))? {
        if let Event::Key(key_event) = event::read()? {
            if key_event.kind == KeyEventKind::Press{
            match key_event.code {
                KeyCode::Char('q') => break,
                KeyCode::Char('h') => {
                    execute!(stdoutt,MoveTo(0, 0), Clear(ClearType::All))?;
                    print_map(&map);


                    stdoutt.flush()?;
                },
                KeyCode::Char('w') => {
                    execute!(stdout(), MoveTo(0, 0))?;
                    move_player_up(&mut map, &mut player);
                    stdout().flush()?;
                },
                KeyCode::Char('s') => {
                    execute!(stdout(), MoveTo(0, 0))?;
                    move_player_down(&mut map, &mut player);
                    stdout().flush()?;
                },
                KeyCode::Char('d') => {
                    execute!(stdout(), MoveTo(0, 0))?;
                    move_player_right(&mut map, &mut player);
                    stdout().flush()?;
                },
                KeyCode::Char('a') => {
                    execute!(stdout(), MoveTo(0, 0))?;
                    move_player_left(&mut map, &mut player);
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