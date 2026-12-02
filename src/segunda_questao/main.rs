// Aqui vai ficar a segunda questão

/*
Parte Dois ---

Isso funcionou perfeitamente! Os Elfos rapidamente localizam todas as engenhocas, aparelhos e aparelhos de que precisam.

Enquanto eles estão carregados no trem, você vai para ajudar os Elfos à procura dos três tipos restantes de coisas que eles precisam: thingamabobs, thingamajigs e parafusos. Um dos Elfos lembra vagamente de seu avô reclamando de como ele tinha que andar todo o caminho através do galpão toda vez que ele precisava de uma coisaamajig, thingamabob, ou um parafuso, já que sempre havia tão poucos recipientes de cada um.

Desta vez, você precisará identificar o três menos comuns IDs na lista. Na lista de exemplos acima, os três IDs menos comuns são 45, 78, e 55; estes multiplicam-se juntos para produzir 193050.

Analise sua lista de identidades novamente. O que você obtém se você multiplicar juntos os três IDs que aparecem com menos frequência?


*/

// A questão pede para identificar os id menos comuns e multiplicar seus valores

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
    itens.sort_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&b.0)));

    // 5° pegar os 3 primeiros números e multiplicar os ids
    let mut produto: u64 = 1;

    for (id, freq) in itens.iter().take(3) {
        println!("Id: {} | frequencia: {}",id, freq);
        produto *= id;
    }

    println!("Produto dos 3 ids mais comuns: {}", produto);
}