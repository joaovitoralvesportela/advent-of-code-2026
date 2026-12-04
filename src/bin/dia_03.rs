// resolução do exercicio de programação 
// do advent of code do 3° dia de dezembro

use std::fs;

fn main() {
    // Lê o arquivo input.txt
    let input = fs::read_to_string("input_3.txt")
        .expect("Erro ao abrir o arquivo input.txt");

    // Transforma o conteúdo em uma matriz
    let grid: Vec<Vec<u8>> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect();

    if grid.is_empty() {
        println!("Arquivo vazio!");
        return;
    }

    let linhas = grid.len();
    let colunas = grid[0].len();

    assert!(
        grid.iter().all(|linha| linha.len() == colunas),
        "O mapa precisa ser retangular."
    );

    let mut total_quadrados: u64 = 0;

    // Percorre todas as posições
    for linha in 0..linhas {
        for coluna in 0..colunas {

            // Verifica se existe uma árvore
            if grid[linha][coluna] != b'#' {
                continue;
            }

            // Calcula a distância máxima possível
            let distancia_maxima = (linhas - 1 - linha)
                .min(colunas - 1 - coluna);

            // Testa diferentes tamanhos de quadrados
            for distancia in 1..=distancia_maxima {

                let superior_direito =
                    grid[linha][coluna + distancia] == b'#';

                let inferior_esquerdo =
                    grid[linha + distancia][coluna] == b'#';

                let inferior_direito =
                    grid[linha + distancia][coluna + distancia] == b'#';

                // Verifica se os quatro cantos possuem árvores
                if superior_direito
                    && inferior_esquerdo
                    && inferior_direito
                {
                    total_quadrados += 1;
                }
            }
        }
    }

    println!("Total de quadrados: {}", total_quadrados);
}