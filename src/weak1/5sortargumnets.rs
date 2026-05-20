use std::env;

fn main() {
    let mut args = env::args().collect::<Vec<String>>();
    args.remove(0);
    // args.sort(); // blazing sort
    args.bubble_sort();

    for item in args {
        println!("{}", item);
    }
}

trait NotBlazingSort {
    fn bubble_sort(&mut self);
}

impl NotBlazingSort for Vec<String> {
    fn bubble_sort(&mut self) {
        let mut swapped = true;

        while swapped {
            swapped = false;

            for i in 0..self.len() - 1 {
                if self[i] > self[i + 1] {
                    self.swap(i, i + 1);
                    swapped = true;
                }
            }
        }

    }
}