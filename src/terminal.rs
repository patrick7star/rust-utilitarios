/*! 
 # Dimensao do terminal(tela)
    Tenta obter as dimensões do terminal, pois tal biblioteca é muito 
 extensa, e utiliza de tal funções bastantes, e nisso recorre a bibliotecas
 externas(aliás está usando uma agora). Por isso vamos tentar criar tais 
 funções manualmente para desutilizar bibliotecas externas que são 
 utilizadas junto com esta, com as usadas internamente aqui para uma função
 tão simples como tal. 

    O que está sendo feito aqui é na verdade uma cópia da atual biblioteca 
 "terminal_size", só que feita manualmente, pelos meus meios encontrados. Não
 vi o código original como é feito. A estrutura deste será igual a dele, 
 dentro de uma estrutura e tal. Porém sem a computabilidade de pixels.

    Claro que têm o fato de tal implementação ser intensamente mais lenta do
 que as geralmente utilizadas.
*/

// Biblioteca padrão do Rust.
use std::process::Command;
use std::str::FromStr;
use std::io::{self, Write, stdin, stdout};
#[cfg(target_os="windows")]
use std::os::windows::raw::HANDLE;
#[cfg(target_os="windows")]
use std::mem::{transmute, zeroed};
use std::time::{Duration};
use std::path::{Path, PathBuf};
use std::fmt::{Display};
use std::fs::{read_dir};

/** Estrutura que "embrulha" um inteiro positivo de 16-bits, este 
 * significando a ***largura*** do terminal. */
pub struct Largura(pub u16);
/** Estrutura que "embrulha" um inteiro positivo de 16-bits, este 
 * significando a **altura** do terminal. */
pub struct Altura(pub u16);

// apelido para melhorar legibilidade.
type TerminalDimensao = Option<(Largura, Altura)>;
type TermLargura      = Result<Largura, &'static str>;
type TermAltura       = Result<Altura, &'static str>;
type Bytes            = Vec<u8>;
// Apelidos tornados públicos:
pub type Dimensao = (u16, u16);
// Nomes em Português e Inglês.
#[cfg(target_os="linux")]
pub enum Urgencia { Low, Normal, Critical, Baixo, Critico}


/**!  Não sei se devo colocar exatamente aqui, porém esta feature já está 
 * martelando minha cabeça a um bom tempo. O negócio é adicionar a famosa
 * aplicação de embrulhar o sistema de notificação do Linux na utilitários.
 * Já que ela e bastante utilizada em outras aplicações, isso aqui traria
 * imediatamente uma nova interface para a maioria delas.
 *   O que me levou a isso é principalmente o sistema de notificações do GNOME
 * que uso no momento, e é bastante mais bonito e ergonomico como interface
 * do que aquele do MATE.
 *   A base do seu escopo foi retirado do projeto 'limpa-downloads', que julgo
 * ser o mais completo entre os espalhados entre as aplicações.
 *
 *   Nota: Por algum motivo não aceitas um argumento do parâmetro 'mensagem' 
 *         como uma string de trilha de dashes(-).
 */
#[cfg(target_os="linux")]
pub fn envia_notificacao<S: AsRef<str> + Display + ?Sized>
 (titulo: &S, mensagem: &S, nome: &S, icone: &S, mini_icone: Option<&S>,
  duracao: Duration, passageira: bool, relevancia: Option<Urgencia>) 
  -> std::io::Result<()>
{
/* Função que realmente puxa uma notificação do sistema, respeitado
 * os parâmetros exigidos. */
   const PROGRAMA: &str = "/usr/bin/notify-send";
   let mensagem = mensagem.as_ref();
   let nome = nome.as_ref();
   let icone = icone.as_ref();
   let miliseg = duracao.as_millis();
   let (prioridade, mini_ico): (&str, &str);
   let nao_listada: &str;

   if let Some(urgencia) = relevancia 
   {
      match urgencia {
         Urgencia::Low | Urgencia::Baixo =>
            { prioridade = "low"; }
         Urgencia::Normal =>
            { prioridade = "normal"; }
         Urgencia::Critical | Urgencia::Critico =>
            { prioridade = "critical"; }
      }
   } else 
      { prioridade = "normal"; }

   if let Some(caminho) = mini_icone 
      { mini_ico = caminho.as_ref(); } 
   else 
      { mini_ico = icone; }

   /* O segundo como não tem o que colocar -- sim, eu tentei uma string vázia
    *  -- então será colocada algo que não afeta a notificação. */
   if passageira { nao_listada = "--transient"; }
   else { nao_listada = "--hint=boolean:transient:false"; }

   let arguments = [
      format!("--expire-time={miliseg}"),
      format!("--icon={}", icone),
      format!("--app-icon={}", mini_ico),
      format!("--app-name={nome}"),
      format!("--urgency={prioridade}"),
      nao_listada.to_string(), 
      titulo.to_string(), mensagem.to_string()
   ];

   if Path::new(PROGRAMA).exists() 
   {
      let mut comando = Command::new(PROGRAMA);

      comando.args(arguments.iter());
      if cfg!(debug_assertions)
         { println!("{:?}", comando); }
      comando.spawn()?.wait()?;
   }

   Ok(())
}

#[cfg(target_os="linux")]
pub fn nome_de_todos_icones_disponiveis_no_sistema() -> Vec<String>
{
   let raiz = Path::new("/usr/share/icons");
   let mut urna = Vec::<PathBuf>::new();
   let _= varredura_por_icones_do_sistema(&raiz, &mut urna);

   urna.into_iter()
   .map(|p| p.file_name().unwrap().to_str().unwrap().to_string())
   .map(|s| s.trim_end_matches(".svg").to_string())
   .map(|s| s.trim_end_matches(".png").to_string())
   .collect::<Vec<String>>()
}

fn varredura_por_icones_do_sistema(raiz: &Path, output: &mut Vec<PathBuf>)
 -> std::io::Result<()>
{
   let arquivo_valido = |path: &Path| {
      let caminhostr = path.to_str().unwrap();

      caminhostr.ends_with(".png") || caminhostr.ends_with(".svg")
   };

   if raiz.is_dir() {
      for entry in read_dir(raiz)? { 
         let entry = entry?;
         let caminho = &entry.path();

         if caminho.is_dir()
            { let _= varredura_por_icones_do_sistema(caminho, output); }
         else if caminho.is_file() && arquivo_valido(caminho)
            { output.push(caminho.to_path_buf()); }
      }
   } else if arquivo_valido(raiz)
      { output.push(raiz.to_path_buf()); }
   Ok(())
}

/**   Tal Função, retorna tupla com dimensão, porém implementação
 * distinta da anterior, encapsulando valores com "structs" ao invés de 
 * Enum's. No fim, ela é apenas um wrap para a função 
 * 'obtem_terminal_dimensão', esta que tem um sufixo dependendo da 
 * plataforma. Com a nova refatoração, o código interno pra fazer isso,
 * ficou fantástico de simples.
 */
pub fn dimensao() -> TerminalDimensao {
   let (altura, largura) = obtem_dimensao_do_terminal_no_linux();

   // Retorno, porém removendo valores dos enum's.
   Some((Largura(largura), Altura(altura)))
}

/** A mesma coisa que dimesão, porém sem tolerância a erros. */
pub fn terminal_dimensao() -> Dimensao { 
   #[cfg(target_os="linux")]
   return obtem_dimensao_do_terminal_no_linux();
   #[cfg(target_os="windows")]
   return obtem_terminal_dimensao_no_windows();
}

/* Retorno mais rápido da `Dimensão` pois usa o API do Windows. Também
 * o tipo de retorno é mais simples, só uma tupla com dois inteiros 
 * positivos de 16-bits, em que, o primeiro é referente as linhas do 
 * terminal, e o segundo as colunas. */
#[cfg(target_os="windows")]
fn obtem_terminal_dimensao_no_windows() -> Dimensao {
/* Diferente das demais, esta aqui, já usa a API padrão do Windows para
 * obter tal valor relativo. Também o retorno é bem simplificado, 
 * quando comparado aos demais, aqui a tupla significa, diretamente,
 * nesta ordem, respectivamente linhas e colunas. */
   #[repr(C)]
   struct COOD { X: i16, Y: i16}

   #[repr(C)]
   struct SMALL_RECT { Left: i16, Top: i16, Right: i16, Bottom: i16 }

   #[repr(C)]
   struct CONSOLE_SCREEN_BUFFER_INFO {
        dwSize: COOD,
        dwCursorPostion: COOD,
        wAttributes: i16,
        srWindow: SMALL_RECT,
        dwMaximumWindowSize: COOD
    }

   const STD_OUT_HANDLE: u32 = u32::MAX - 11;

    /* Depois de ter definido todas estruturas necessárias acima, que
     * são nativa do Windows, e que são usada nas declarações e 
     * chamadas abaixo, então "declaramos" as funções em si. */
    extern "C" {
        fn GetStdHandle(_: u32) -> HANDLE;
        fn GetConsoleScreenBufferInfo
          (_: HANDLE, _: *mut CONSOLE_SCREEN_BUFFER_INFO) -> bool;
    }

    let mut info: CONSOLE_SCREEN_BUFFER_INFO;
    let console: HANDLE; 
    let ptr_info: *mut CONSOLE_SCREEN_BUFFER_INFO;

    // Apelido para encurtar tipo de variável.
    type CSBI = CONSOLE_SCREEN_BUFFER_INFO;

    unsafe { 
        console = GetStdHandle(STD_OUT_HANDLE);
        info = zeroed();
        ptr_info = transmute::<&mut CSBI, *mut CSBI>(&mut info);
         GetConsoleScreenBufferInfo(console, ptr_info);
    };

    (info.dwSize.Y as u16, info.dwSize.X as u16)
}

/** De forma direta, retorna o Enum contendo apenas a largura do 
 * terminal. 
 *
 * *NOTA:* Apenas um 'wrapping' da função 'dimensão'. Isso faz uma redução
 * de código brutal. O futuro é descontinuar tais funções o quão rápido 
 * possível. O modo de ele retornar um erro, por chamar tal função do 
 * sistema está sendo descontinuado. Mais por motivos de compatibilidade,
 * ainda deixarei tais tipos de funções aqui. Que sem falar, são bastante
 * indiretas no retorno também. Que palhaçada é essa de Largura/Altura 
 * 'enum'. Nem lembro por que fiz assim. 
 */
pub fn terminal_largura() -> TermLargura 
   { Ok(dimensao().unwrap().0) }

/** Diretamente, retorna o Enum apenas com um inteiro de 16-bits 
 * *encapsulado* como dado dentro dele. */
pub fn terminal_altura() -> TermAltura 
    { Ok(dimensao().unwrap().1) }

/** Como sem um nome de módulo no momento, vamos colocar aqui a 
 * implementação de um prompt genérico. 
 */
pub fn lanca_prompt(dica:&str) -> String {
   // formantando dica.
   let dica = format!("{}: ", dica);
   let mut saida = stdout();
   let entrada = stdin();
   // buffer.
   let mut conteudo = String::new();

   // escreve o prompt.
   saida.write(dica.as_bytes()).unwrap();
   // sem guardar no buffer para ir antes do 'stdin'.
   saida.flush().unwrap();

   // retornando conteudo digitado.
   entrada.read_line(&mut conteudo).unwrap();
   // removendo quebra-de-linha.
   conteudo.pop().unwrap();
   return conteudo;
}


/* Faz, por enquanto, a função de obter e processar os dados, referentes as
 * dimensões do terminal em questão, pro Linux especificamente. Futuramente,
 * posso acoplar a função específica de outras plataformas, e tornar 
 * tal função com um nome mais genérico. */
#[cfg(target_os="linux")]
fn obtem_dimensao_do_terminal_no_linux() -> Dimensao {
   let nomes_das_funcoes = [
      stringify! (roda_comando_que_informa_dimensao_do_terminal_no_linux),
      stringify! (separa_bytes_referentes_a_cada_comprimento)
   ];
   // Melhores nomes prás funções utilizadas:
   let particionamento = separa_bytes_referentes_a_cada_comprimento;
   let conversao_em_str = converte_bytes_em_seus_respectivos_valores;

   match roda_comando_que_informa_dimensao_do_terminal_no_linux()
   {
      Ok(array) => 
      {
         match particionamento(array.clone())
         {
            Some(tupla_in) => {
               let (altura, largura) = conversao_em_str(tupla_in);

               (altura, largura)

            } None => { 
               let slice = array.as_slice();
               let errofmt = String::from_utf8_lossy(slice);
               let funcao = nomes_das_funcoes[1];

               eprintln!("{errofmt}\nErro na função '{}'", funcao); 
               // Retorna um valor padrão em caso de erro.
               (100, 100) 
            }
         }
      } Err(_) => { 
         let funcao = nomes_das_funcoes[0];
         panic!("Erro ao chamar a função '{}'", funcao); 
         }
   }
}

/* Roda o programa que informa as dimensões do shell em que foi chamada, 
 * e tenta extrair os bytes da string. Isso para que possa passar por uma
 * 'pipeline' de processamento posterior. 
 */
fn roda_comando_que_informa_dimensao_do_terminal_no_linux() 
 -> io::Result<Bytes> 
{
    match Command::new("tput").arg("lines").arg("cols").output() {
       Ok(saida) => Ok(saida.stdout),
       Err(erro) => 
          { eprintln!("{erro}"); Err(erro) }
   }
}

/* Pega os bytes que foram extraidos do comando rodado, então tenta 
 * separa-lo de acordo, e fazer um miniprocessamento(que seria algo como,
 * retirar byte de quebra-de-linha, provavelmente). Em casso de erro, uma
 * entrada inválida, ele não retorna a tupla com os bytes particionados. Ou
 * impossível alguma array dinâmica vázia, não sei ainda.
 */
fn separa_bytes_referentes_a_cada_comprimento
  (input: Bytes) -> Option<(Bytes, Bytes)>
{
   /* Reparte a array de bytes em duas: bytes da linha e bytes das 
    * coluna. */
   let mut caracteres = input.split_inclusive(|x| *x == 10);
   let (mut linhas, mut colunas): (Bytes, Bytes);

   linhas = match caracteres.next() {
      Some(bytes) => bytes.to_vec(),
      None => { return None; }
   };
   colunas = match caracteres.next() {
      Some(bytes) => bytes.to_vec(),
      None => { return None; }
   };

   // Retirando o último byte de cada, que representa quebra-de-linha.
   match linhas.pop() { None => {return None; } Some(_) => () }
   match colunas.pop() { None => {return None; } Some(_) => () }

   Some((linhas, colunas))
}

fn converte_bytes_em_seus_respectivos_valores
  (input: (Bytes, Bytes)) -> Dimensao 
{
   let linhas = String::from_utf8_lossy(&input.0[..]);
   let colunas = String::from_utf8_lossy(&input.1[..]);
   // Valores padrões caso a conversão dê errado.
   const LIN: u16 = 25;
   const COL: u16 = 80;

   (
      u16::from_str(&linhas).unwrap_or(LIN), 
      u16::from_str(&colunas).unwrap_or(COL)
   )
}


#[cfg(target_os="linux")]
#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
   use super::*;
   use crate::aleatorio::sortear;
   
   #[test]
   #[ignore="Envia uma notificação"]
   fn popup_de_notificacao_com_icones_aleatorios()
   {
      let mut icones = nome_de_todos_icones_disponiveis_no_sistema();
      let indice = sortear::usize(0..=icones.len());
      let miniicone =  icones.swap_remove(indice);
      let icone = icones.swap_remove(indice - 1);
      let body = &"###".repeat(7);
      let sumary = &"**".repeat(3);
      let app_name = &"=".repeat(3);
      let _= envia_notificacao(
         sumary, body, app_name,
          &icone, Some(&miniicone), 
         // "printer-error", Some("printer-error"),
         Duration::from_secs(800), 
         false, Some(Urgencia::Normal)
         );
   }

   #[test]
   fn recolhendo_icones_no_sistema_utilizaveis_na_funcao()
   {
      let output = nome_de_todos_icones_disponiveis_no_sistema();

      for item in output.into_iter()
         { println!("\t- {}", item); }
   }

   #[test]
   #[ignore="Envia muitas notificações"]
   fn algumas_mensagens_com_argumentos_diferentes()
   {
      let _= envia_notificacao(
         "A Garota Do Valle",
         "Era uma vez uma menina muito doce chamada Moranguinho.", 
         "MorangoApp", 
         "/usr/share/icons/hicolor/scalable/status/weather-clear-large.svg",
         None, Duration::from_secs(1700), false, Some(Urgencia::Normal)
         );
      let _= envia_notificacao(
         "A Garota Do Valle",
         "Era uma vez uma menina muito doce chamada Moranguinho.", 
         "LivroApplication", 
         "calibre-gui", None,
         Duration::from_secs(700),
         false, Some(Urgencia::Normal)
         );
      let _= envia_notificacao(
         "Pé Grande de Volta",
         "Foi avistado na floresta às 8PM um bixo gigante mais ou menos 2m \
         de altura vagando nas margens da estradas rurais",
         "UM PÉ GIGANTE", 
         "gnome-logo-text", None,
         Duration::from_secs(1000),
         false, Some(Urgencia::Critical)
         );
      let _= envia_notificacao(
         "A Garota Do Valle",
         "Era uma vez uma menina muito doce chamada Moranguinho.", 
         "LivroApplication", 
         "calibre-gui", None,
         Duration::from_secs(700),
         false, Some(Urgencia::Normal)
         );
      let _= envia_notificacao(
         "Impressora Não Funcionando",
         "A conexão da impressão do que foi demandado está à caminho \
         porém está travando também!!",
         "IMpresÃO", "printer-network", Some("printer-error"),
         Duration::from_secs(2000),
         false, Some(Urgencia::Baixo)
            );
      let _= envia_notificacao(
         "Bluetooth enviou 5GB",
         "Isso é uma grande quantidade de informação!",
         "bluetooth-sender", "bluetooth-symbolic", 
         Some("bluetooth-acquiring-symbolic"),
         Duration::from_secs(5000),
         true, Some(Urgencia::Normal)
            );
   }

   #[test]
   #[ignore="Envia notificações"]
   fn notificacao_transient_parece_nao_ficar_catalogada()
   {
      // Deste modo para reijeitar a hipótese de que a ordem é relevante.
      if sortear::bool() {
         println!("Primeiro o 'passageiro'.");

         let _= envia_notificacao(
            "Bluetooth enviou 5GB",
            "Isso é uma grande quantidade de informação!",
            "bluetooth-sender", "bluetooth-symbolic", 
            Some("bluetooth-acquiring-symbolic"),
            Duration::from_secs(5000),
            true, Some(Urgencia::Normal)
               );

         let _= envia_notificacao(
            "Impressora Não Funcionando",
            "A conexão da impressão do que foi demandado está à caminho \
            porém está travando também!!",
            "IMpresÃO", "printer-network", Some("printer-error"),
            Duration::from_secs(2000),
            false, Some(Urgencia::Baixo)
               );
      } else {
         println!("Primeiro o não passageiro.");

         let _= envia_notificacao(
            "Impressora Não Funcionando",
            "A conexão da impressão do que foi demandado está à caminho \
            porém está travando também!!",
            "IMpresÃO", "printer-network", Some("printer-error"),
            Duration::from_secs(2000),
            false, Some(Urgencia::Baixo)
               );
         let _= envia_notificacao(
            "Bluetooth enviou 5GB",
            "Isso é uma grande quantidade de informação!",
            "bluetooth-sender", "bluetooth-symbolic", 
            Some("bluetooth-acquiring-symbolic"),
            Duration::from_secs(5000),
            true, Some(Urgencia::Normal)
               );
      }
   }

   #[test]
   fn conversao_em_numeros_inteiros_dos_bytes_extraidos() {
      let nome_a = stringify!
         (roda_comando_que_informa_dimensao_do_terminal_no_linux);
      let nome_b = stringify!
         (separa_bytes_referentes_a_cada_comprimento);

      match roda_comando_que_informa_dimensao_do_terminal_no_linux()
      {
         Ok(In) => 
         {
            match separa_bytes_referentes_a_cada_comprimento(In)
            {
               Some((lin_bytes, col_bytes)) => {
                  println!(
                     "Parte(A): {:?}\nParte(B): {:?}", 
                     lin_bytes, col_bytes
                  );
                  
                  let tupla_in = (lin_bytes, col_bytes);
                  let rotina = converte_bytes_em_seus_respectivos_valores;
                  let tupla_out = rotina(tupla_in);

                  println!(
                     "Linhas: {}  Colunas: {}", 
                     tupla_out.0, tupla_out.1
                  );
               } None =>
                  { assert!(false, "Erro ao chamar função '{}'.", nome_b); }
            }
         } Err(_) => 
            { assert!(false, "Erro ao chamar a função '{}'", nome_a); }
      }
   }

   #[test]
   fn dividindo_bytes_de_cada_comprimento_devidamente() {
      let nome = stringify!
         (roda_comando_que_informa_dimensao_do_terminal_no_linux);
      match roda_comando_que_informa_dimensao_do_terminal_no_linux()
      {
         Ok(In) => 
         {
            match separa_bytes_referentes_a_cada_comprimento(In)
            {
               Some((lin_bytes, col_bytes)) => {
                  println!(
                     "Parte(A): {:?}\nParte(B): {:?}", 
                     lin_bytes, col_bytes
                  );
               } None =>
                  { assert!(false, "Erro ao chamar função 'separa'."); }
            }
         } Err(_) => 
            { assert!(false, "Erro ao chamar a função '{}'", nome); }
      }
   }

   #[test]
   fn fonte_primaria_dos_dados_obtidos() {
      let rotina = roda_comando_que_informa_dimensao_do_terminal_no_linux;
      let output_a = rotina().unwrap();
      let output_b = &output_a.as_slice();
      let output_c = String::from_utf8_lossy(output_b);

      println!("Bytes: {:?}", output_a);
      println!("String formatada: \"{}\"", output_c);
   }

   #[test]
   fn testa_dimensao() {
      let (largura, altura):(u16, u16);
      if let Some((Largura(l), Altura(h))) = dimensao()
         { largura = l; altura = h; }
      else 
         { largura = u16::MIN; altura = u16::MAX; }
      assert!(dbg!(largura) > dbg!(altura));
   }

   #[test]
   fn funcaoTL() {
      match terminal_largura() {
         Ok(Largura(l)) => 
            { assert_eq!(l, 85); }
         Err(erro) => { 
            println!("{}", erro); 
            assert!(false);
         }
      };
   }

   #[test]
   fn funcaoTA() {
      match terminal_altura() {
         Ok(Altura(h)) => 
            { assert_eq!(h, 28); }
         Err(erro) => { 
            println!("{}", erro); 
            assert!(false);
         }
      };
   }

   #[test]
   fn testa_lanca_prompt() {
      let msg:&str = "digite mensagem-chave('chocolate')";
      let conteudo = super::lanca_prompt(msg);
      if cfg!(windows) { 
         // desconsiderando o recuo.
         let fim = conteudo.len() - 1;
         let chocolate = conteudo.get(0..fim).unwrap();
         assert_eq!(chocolate, "chocolate");
      } else 
        { assert_eq!(conteudo, "chocolate"); }
   }
}

#[cfg(test)]
#[cfg(target_os="windows")]
#[allow(non_snake_case)]
mod tests {
/* Bloco de teste que apenas é compilado para plataformas Windows.*/
   use super::*;
   use std::time::{Instant, Duration};

   #[test]
   fn funcaoNativaDoOS() {
      let clock = Instant::now();
      let dim = terminal_dimensao();
      let ta = clock.elapsed();
      let (Largura(l), Altura(h)) = dimensao().unwrap();
      let tb = clock.elapsed() - ta;
      let razao = tb.as_secs_f32() / ta.as_secs_f32();

      println!("Dimensão antiga: {}x{}", h, l); 
      assert_eq!(dim.0, h);
      assert_eq!(dim.1, l);
      println!("Dimensão do API: {:?}", dim);
      println!("Tempo do novo: {:#?}\nTempo do antigo: {:#?}", ta, tb);
      println!("Ele é quase {} mais rápido!", razao);
      assert!(ta < tb);
    }

   #[test]
   #[ignore="Preciso de iteração com o GUI"]
   fn valorRecuperadoEmTempoDeExecucao() {
       println!("Linhas x Colunas:");
        for _ in 1..=27 {
            let dim = terminal_dimensao();
            println!("\t{} x {}", dim.0, dim.1);
            std::thread::sleep(Duration::from_millis(800));
        }
    }
}
