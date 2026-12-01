use std::path::Path;
use std::fs::File;
use std::io::BufWriter;

struct Automaton {
    size : usize,
    rule : [u8; 8],
    state : Vec<u8>,
}
impl Automaton {
    fn init(mut nb_rule: u8, size: usize) -> Self {
        let mut rule = [0; 8];
        for i in (0..8).rev() {
            rule[i] = nb_rule % 2;
            nb_rule = nb_rule/2;
        }
        let mut state = vec![0;size];
        state[size-1] = 1;
        Self {
            size,
            rule,
            state
        }
    }

    fn update_state(&mut self) {
        let mut next = vec![0;self.size];
        let mut c1;
        let mut c2;
        let mut c3;
        for i in 0..self.size {
            if i <= 0 {
                c1 = 0;
            }
            else {
                c1 = self.state[i-1];
            }
            c2 = self.state[i];
            if i >= self.size-1 {
                c3 = 0;
            }
            else {
                c3 = self.state[i+1];
            }
            match (c1,c2,c3) {
                (0,0,0) => next[i] = self.rule[7],
                (0,0,1) => next[i] = self.rule[6],
                (0,1,0) => next[i] = self.rule[5],
                (0,1,1) => next[i] = self.rule[4],
                (1,0,0) => next[i] = self.rule[3],
                (1,0,1) => next[i] = self.rule[2],
                (1,1,0) => next[i] = self.rule[1],
                (1,1,1) => next[i] = self.rule[0],
                _ => println!("Problème"),
            };
        }
        self.state = next;
    }

    fn print_state(&self) {
        for i in 0..self.size {
            print!("{}", self.state[i]);
        }
        println!("");
    }
}


fn create_png(mut a : Automaton, repetitions : u32){
    let path = Path::new(r"C:/Users/jarod/code/rust/rule_110/images/image.png");
    let file = File::create(path).unwrap();
    let ref mut w = BufWriter::new(file);

    let mut encoder = png::Encoder::new(w, a.size as u32, repetitions+1); 
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();

    let mut data = Vec::new(); 
    for j in 0..a.size {
        data.push(255*(1-a.state[j]));
    }

    for _i in 0..repetitions {
        a.update_state();
        for j in 0..a.size {
            data.push(255*(1-a.state[j]));
        }
    }

    writer.write_image_data(&data).unwrap(); 
}


fn main() {
    let rule = 110;
    let size = 500;
    let repetitions = 500;

    let a = Automaton::init(rule, size);

    /*
    a.print_state();
    for _i in 0..repetitions {
        a.update_state();
        a.print_state();
    }
    */

    create_png(a, repetitions);
}
