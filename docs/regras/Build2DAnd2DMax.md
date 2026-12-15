# 2D e 2D MAX

O 2D MAX é praticamente igual ao 2D em tudo. A diferença está no que a build monta no final.

## 2D

O modo 2D recebe dois arquivos `.txt`.

Isso é bom e leve: a interface é descrita nesses dois arquivos de texto e o restante do sistema lê e usa essa descrição.

## 2D MAX

O modo 2D MAX não montará os dois arquivos `.txt`.

Em vez disso, ele montará um arquivo Rust traduzido para binário.

Nesse arquivo, talvez já esteja também o backend dos elementos. Assim, o resultado não seria só a descrição da interface, mas também parte do comportamento e da implementação dos elementos compilada junto.

Isso também abre espaço para outras formas de backend. Por exemplo, um backend usando OpenGL em vez de Vulkan.

## Estado atual

O 2D MAX ainda não está implementado.

No menu do Build, ele é a opção `1) 2DMAX`, apenas como placeholder. O 2D continua sendo a opção `2) 2D`.

## Papel do tradutor e do Build

O tradutor continua gerando os arquivos `.txt`, mas também gera Rust. Existem pastas para isso.

Quem copia é o Build.

Ou seja: o tradutor traduz e gera os arquivos nas pastas dele; o Build é quem copia e monta o resultado final de cada modo.

O tradutor não deve ser limitado por causa dos modos. Ele continua montando várias coisas; no modo certo, copiam-se as coisas certas.

No DogRock, essas pastas são `Creator/DogRock/Generators/TXT/` para os `.txt` do 2D e `Creator/DogRock/Generators/RS/` para o Rust do 2D MAX.
