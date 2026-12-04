use std::fs;

fn color_index(color: char) -> Result<usize, String> {
    match color {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err(format!("Cor inválida: {}", color)),
    }
}

fn process_program(program: &str) -> Result<usize, String> {

    // Contar as instruções disponíveis
    let mut quantidades = [0; 6];

    for color in program.chars() {
        let indice = color_index(color)?;
        quantidades[indice] += 1;
    }

    // Estado inicial do robô
    let mut atual = 0;
    let mut distancia_total = 0;

    // Processar todas as instruções
    let total_instrucoes = program.chars().count();

    for _ in 0..total_instrucoes {

        // Procurar a maior distância disponível
        for distancia in (1..=6).rev() {

            let destino = (atual + distancia) % 6;

            if quantidades[destino] > 0 {

                quantidades[destino] -= 1;
                distancia_total += distancia;
                atual = destino;

                break;
            }
        }
    }

    Ok(distancia_total)
}

fn main() {

    // Ler o arquivo input.txt
    let program = fs::read_to_string("input_2.txt")
        .expect("Erro ao abrir o arquivo input_2.txt");

    // Remover espaços e quebras de linha externas
    let program = program.trim();

    // Processar as instruções
    match process_program(program) {

        Ok(resultado) => {
            println!("Distância total: {}", resultado);
        }

        Err(erro) => {
            println!("Erro: {}", erro);
        }
    }
}