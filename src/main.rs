use std::{
    io,
    io::{stdout, Write}
};
use crabby_exo::board::{Board};
use crabby_exo::vector::{Vector2Int};

use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    terminal,
    cursor,
    cursor::{Hide, Show},
    execute,
};

fn Game(
    board: &mut Board
) -> Result<(), Box<dyn std::error::Error>> {
    let mut cur = Vector2Int::new(0, 0);

    execute!(
        stdout(),
        Hide,
    );
    loop {
        if let Event::Key(KeyEvent {
            code,
            kind: KeyEventKind::Press,
            ..
        }) = event::read()?
        {
            // Get key
            match code {
                KeyCode::Char('q') | KeyCode::Esc => {
                    break Ok(());
                }
                KeyCode::Char('w') => {cur.y = std::cmp::max(cur.y - 1, 0);}
                KeyCode::Char('a') => {cur.x = std::cmp::max(cur.x - 1, 0);}
                KeyCode::Char('s') => {cur.y = std::cmp::min(cur.y + 1, board.size as i32 - 1);}
                KeyCode::Char('d') => {cur.x = std::cmp::min(cur.x + 1, board.size as i32 - 1);}
                KeyCode::Enter => {
                    // TODO: Implement Enter and place
                    board.place(cur);
                    board.side = (board.side + 1) % 2; 
                }
                _ => {}
            }

            execute!(
                stdout(),
                terminal::Clear(terminal::ClearType::FromCursorDown),
            );
            //Display
            board.display(Some(cur));

            execute!(
                stdout(),
                cursor::MoveUp(board.size as u16 - 1),
                cursor::MoveToColumn(0),
            )?;


            stdout().flush()?;
        }
    }
}

fn main() -> io::Result<()> {
    // setuo 
    let mut board = Board::new(3);

    // main loop
    terminal::enable_raw_mode()?;

    println!("Press any key to start!\r");
    Game(&mut board);
    execute!(
        stdout(),
        Show,
    );

    terminal::disable_raw_mode();
    println!("");
    board.display(None);
    Ok(())
}
