extern crate utilitarios;

use std::io::{self};
use std::thread::{sleep};
use std::time::{Duration};
use utilitarios::terminal::{terminal_dimensao};


#[test]
fn obtencao_da_dimensao_e_print()
{
   const RITMO: Duration = Duration::from_millis(800);

   for _ in 1..10 {
      let dimensao = terminal_dimensao();

      println!("{:?}", dimensao);
      sleep(RITMO);
   }
}
