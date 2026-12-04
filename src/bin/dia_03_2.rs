use std::collections::HashSet;
use std::fs;

fn main() {
    // Lê o conteúdo do arquivo input.txt
    let input = fs::read_to_string("input_3.txt").expect("Falha ao ler o arquivo input.txt");

    // Extrai as coordenadas (linha, coluna) de todas as árvores ('#')
    let mut trees = HashSet::new();
    for (r, line) in input.lines().enumerate() {
        for (c, ch) in line.trim().chars().enumerate() {
            if ch == '#' {
                trees.insert((r as isize, c as isize));
            }
        }
    }

    // Converte para Vec para iterar pelos pares por índice
    let tree_list: Vec<(isize, isize)> = trees.iter().copied().collect();
    let mut squares_times_four = 0;

    for (i, &(r1, c1)) in tree_list.iter().enumerate() {
        for (j, &(r2, c2)) in tree_list.iter().enumerate() {
            if i == j {
                continue;
            }

            let dr = r2 - r1;
            let dc = c2 - c1;

            // Rotaciona o vetor da aresta em 90 graus para encontrar os outros dois vértices
            let p3 = (r2 + dc, c2 - dr);
            let p4 = (r1 + dc, c1 - dr);

            if trees.contains(&p3) && trees.contains(&p4) {
                squares_times_four += 1;
            }
        }
    }

    // Cada quadrado é contado 4 vezes (uma vez para cada aresta orientada)
    println!("Total de quadrados: {}", squares_times_four / 4);
}