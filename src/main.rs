use macroquad::{prelude::*};

fn window_conf() -> Conf {
	Conf {
		window_title: "Conway's Game of Life".to_owned(),
		window_resizable: false,
		window_height: 500,
		window_width: 640,
		..Default::default()
	}
}

fn draw_lines() -> () {
	for x in (0..=640).step_by(20) {
		draw_line(
			x as f32, 0.0,
			x as f32, screen_height()-40.0,
			1.0, WHITE	
		);
	};

	for y in (0..480).step_by(20) {
		draw_line(
			0.0, y as f32,
			screen_width(),  y as f32,
			1.0, WHITE	
		);
	};

	()
}

fn draw_cells(new_field: [[u8; 24]; 32]) -> () {
	for row in 0..32{
		for col in 0..23{
			if new_field[row as usize][col as usize] == 1 {
				draw_rectangle(
					row as f32 * 20.0, col as f32 * 20.0,
					20.0, 20.0, WHITE);
			}
		}
	}
}

fn take_usr_input(old_field: &mut [[u8; 24]; 32]) -> () {
	if is_mouse_button_down(MouseButton::Left){
		let mouse_pos: (f32, f32)  = mouse_position();
		let square_pos: (u32, u32) = (mouse_pos.0 as u32 / 20, mouse_pos.1 as u32 / 20);
		if (0..32).contains(&square_pos.0) 
			&& (0..23).contains(&square_pos.1) {
				old_field[square_pos.0 as usize][square_pos.1 as usize] = 1;
		}
	}
}

fn toggle_pause(is_paused: &mut bool) -> () {
	if is_key_pressed(KeyCode::Space){
		if *is_paused == true {
			*is_paused = false;
		} else {
			*is_paused = true;
		}
	}
}

fn calc_new_field(old_field: &mut [[u8; 24]; 32], new_field: &mut [[u8; 24]; 32]) -> () {
	for row in 0..32{
		for col in 0..24{
			let neighbours: u8 = count_neighbours(old_field, row, col);	
			
			let row: usize = row as usize;
			let col: usize = col as usize;

			match neighbours {
				2 => new_field[row][col] = old_field[row][col],
				3 => new_field[row][col] = 1,
				_ => new_field[row][col] = 0
			}
		}
	}
}

fn count_neighbours(old_field: &mut [[u8; 24]; 32], row: i8, col: i8) -> u8 {
	let mut neighbours: u8 = 0;
	for neighbour_row in row-1..=row+1{
		for neighbour_col in col-1..=col+1{

			if (0..32).contains(&neighbour_row) && 
				(0..24).contains(&neighbour_col){
					if neighbour_row == row && neighbour_col == col{
						continue;
					} else {
						neighbours += old_field[neighbour_row as usize][neighbour_col as usize];
					}
			}

		}
	}
	neighbours
}

#[macroquad::main(window_conf)]
async fn main() {
	let mut old_field:[[u8; 24]; 32] = [[0; 24]; 32];
	let mut new_field:[[u8; 24]; 32] = [[0; 24]; 32];

	let mut is_paused: bool = true;

	loop {
		toggle_pause(&mut is_paused);
		take_usr_input(&mut old_field);

		clear_background(BLACK);
		draw_lines();
		draw_text(if is_paused{"PAUSE"} else {"PLAY"}, 
			10.0, 495.0, 60.0, WHITE);

		if is_paused == false {
			calc_new_field(&mut old_field, &mut new_field);
			old_field = new_field;
			draw_cells(new_field);
		} else {
			draw_cells(old_field);
		}

		next_frame().await
	}
}