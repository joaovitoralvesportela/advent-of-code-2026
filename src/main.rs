/*
resolução do problema em python

from collections import Counter

# 1. Criar um Counter vazio
frequencia = Counter()

# 2. Percorrer cada linha do arquivo
with open("input.txt") as f:
    for linha in f:
        linha = linha.strip()

        if not linha:
            continue

        # 3. Contar as ocorrências dos IDs
        frequencia[int(linha)] += 1

# 4. Ordenar pela frequência e pelo ID, em ordem decrescente
top3 = sorted(
    frequencia.items(),
    key=lambda x: (-x[1], -x[0])
)[:3]

# 5. Multiplicar os três IDs
produto = 1

for id_, freq in top3:
    print(f"ID: {id_} | Frequência: {freq}")
    produto *= id_

print(f"Produto dos 3 IDs mais comuns: {produto}")

*/

// fazer o código para a solução em rust

use std::collections::HashMap;
use std::fs;

fn main() {
    // 1° Criar um hashmap Vazio
    let mut frequencia: HashMap<u64, u32> = HashMap::new();

    // 2° Ler o arquivo e pecorrer cada linha
    let conteudo = fs::read_to_string("src/input.txt").expect("Não foi possivel ler o arquivo!");
    
    for linha in conteudo.lines() {
        let linha = linha.trim();

        if linha.is_empty() {
            continue;
        }

        // 3° Cortar as ocorrências do ID
        let id: u64 = linha.parse().expect("linha não é um número válido!");
        *frequencia.entry(id).or_insert(0) += 1;
    }

    // 4° Ordenar pela frequência e pelo id, em ordem decrescente

    let mut itens: Vec<(u64, u32)> = frequencia.into_iter().collect();
    itens.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    // 5° pegar os 3 primeiros números e multiplicar os ids
    let mut produto: u64 = 1;

    for (id, freq) in itens.iter().take(3) {
        println!("Id: {} | frequencia: {}",id, freq);
        produto *= id;
    }

    println!("Produto dos 3 ids mais comuns: {}", produto);
}

// Resposta da questão: 100387260