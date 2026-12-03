use std::fs;

fn color_index(color: char) -> u32 {
    
    match color {
        
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Cor Inválida: {}", color),
    }
}

fn calculate_distance(current: u32, destination: u32) -> u32 {
    
    let d = (destination + 6 - current) % 6;
    
    if d == 0 {
        6
    } else {
        d
    }
}

fn process_program(program: &str) -> u64 {
    let mut atual: u32 = 0;
    let mut distancia_total: u64 = 0;
    
    for instruction in program.chars() {
        let destino = color_index(instruction);
        let distancia = calculate_distance(atual, destino);
        
        distancia_total += distancia as u64;
        atual = destino;
    }
    distancia_total
}

fn main(){
    
    // teste das funções
    assert_eq!(calculate_distance(0, 1), 1);
    assert_eq!(calculate_distance(0, 0), 6);
    assert_eq!(calculate_distance(5, 0), 1);
    
    assert_eq!(process_program("obbvb"), 16);
    assert_eq!(process_program("roygbv"), 11);
    assert_eq!(process_program("vbgyor"), 30);
    assert_eq!(process_program("vvvvvv"), 35);
    
    // executar com input real
    
    let conteudo = fs::read_to_string("input_2.txt").expect("Não foi possivel ler o arquivo .txt");
    let programa = conteudo.trim();
    
    let resultado = process_program(programa);
    println!("Distância total: {}", resultado);
}