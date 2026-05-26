fn main() {
    welcome_to_game();
    game_rules();
}

fn welcome_to_game() {
    println!("********************************************");
    println!("*                                          *");
    println!("*    Bem-vindo ao Jogo da Adivinhação!     *");
    println!("*                                          *");
    println!("********************************************");
}

fn game_rules() {
    println!("* Regras do Jogo:");
    println!(" => 1. O computador irá escolher um número aleatório entre 1 e 100.");
    println!(" => 2. Você deve tentar adivinhar o número escolhido pelo computador.");
    println!(" => 3. Após cada tentativa, o computador irá informar se o número é maior ou menor que o número escolhido.");
    println!(" => 4. Você tem 10 tentativas para adivinhar o número. Boa sorte!\n");
}
