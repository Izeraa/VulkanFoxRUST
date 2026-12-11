//! WolfTranslate: percorre o WolfTree e junta os pedaços de cada elemento no .txt final.
//!
//! O WolfTranslate não conhece o backend. Quem sabe gerar o pedaço de cada elemento
//! é o preset (ex.: DogRock, Vulkan 2D), passado como função em `gerar`.
//! Assim cada backend tem o seu tradutor, e o WolfTranslate só monta.

use super::wolfstorm_elements_2d::Element;
use super::wolfstorm_tree_2d::Tree;

/// Monta o .txt de uma árvore.
/// `nome_arquivo` aparece no cabeçalho (ex.: "FrontEnd_Vulkan.txt");
/// `gerar` devolve o pedaço de um elemento (ex.: o `gerar` do preset Vulkan 2D).
pub fn traduzir(tree: &Tree, nome_arquivo: &str, gerar: fn(&Element) -> String) -> String {
    let mut txt = String::new();
    txt.push_str(&format!("# {} — Gerado pelo WolfTranslate\n", nome_arquivo));
    txt.push_str(&format!("# Elementos: {}\n", tree.nodes.len()));

    // posição de cada nó na saída (a ordem de percurso do WolfTree)
    let mut posicao = vec![0usize; tree.nodes.len()];
    for (i, id) in tree.order.iter().enumerate() {
        posicao[id.0] = i;
    }

    for (i, id) in tree.order.iter().enumerate() {
        let no = &tree.nodes[id.0];
        txt.push_str(&format!("\n[ELEMENT_{}]\n", i));
        if let Some(pai) = no.parent {
            txt.push_str(&format!("parent_index={}\n", posicao[pai.0]));
            let pai_id = &tree.nodes[pai.0].element.core().id;
            if !pai_id.is_empty() {
                txt.push_str(&format!("parent_id={}\n", pai_id.replace('\n', " ")));
            }
        }
        txt.push_str(&format!("depth={}\n", no.depth));
        txt.push_str(&format!("child_count={}\n", no.children.len()));
        txt.push_str(&gerar(&no.element));
    }
    txt
}

#[cfg(test)]
mod testes {
    use super::*;
    use super::super::wolfstorm_elements_2d::{Button, Head, Window};

    fn so_o_id(e: &Element) -> String {
        format!("id={}\n", e.core().id)
    }

    fn arvore() -> Tree {
        let mut head = Head::default();
        head.core.id = "topo".to_string();
        let mut botao = Button::default();
        botao.core.id = "salvar".to_string();
        let mut janela = Window::default();
        janela.core.id = "janela".to_string();
        janela.children = vec![Element::Head(head), Element::Button(botao)];
        Tree::montar(Element::Window(janela))
    }

    #[test]
    fn monta_hierarquia_e_indice_por_id() {
        let t = arvore();
        assert_eq!(t.nodes.len(), 3);
        assert_eq!(t.root.map(|n| n.0), Some(0));
        assert_eq!(t.nodes[0].children.len(), 2);
        assert_eq!(t.achar("salvar").map(|n| n.depth), Some(1));
        // os filhos aninhados foram movidos para nós próprios
        match &t.nodes[0].element {
            Element::Window(w) => assert!(w.children.is_empty()),
            _ => panic!("a raiz deveria ser o Window"),
        }
    }

    #[test]
    fn traduz_na_ordem_de_percurso() {
        let txt = traduzir(&arvore(), "FrontEnd_Vulkan.txt", so_o_id);
        assert!(txt.contains("# Elementos: 3"));
        assert!(txt.contains("[ELEMENT_0]\ndepth=0\nchild_count=2\nid=janela\n"));
        assert!(txt.contains("[ELEMENT_2]\nparent_index=0\nparent_id=janela\n"));
    }
}
