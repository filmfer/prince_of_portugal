# Prince of Portugal

**Um jogo de plataformas e espadas com D. Afonso Henriques, o primeiro Rei de Portugal.**
Uma homenagem aos jogos de computador dos anos 80, feita por **FilMFer – Game Division**.

> [!IMPORTANT]
> **Este jogo é apenas uma prova de conceito.** Não é um produto finalizado nem comercial:
> pode ter erros, o equilíbrio do jogo não está afinado e partes dele podem mudar ou desaparecer.
> É distribuído gratuitamente, sem garantias e sem suporte.

![Ecrã de título: o castelo de Guimarães ao luar](docs/images/titulo.png)

Oito missões levam-te de Guimarães, em 1128, à conquista de Lisboa e do Castelo dos Mouros, em 1147.
Pelo caminho passas por Tomar, Aljubarrota, Ceuta, uma caravela amotinada e o Cabo das Tormentas.
É uma lenda: o primeiro rei viaja através dos séculos.

![Um combate em Aljubarrota, junto às covas de lobo](docs/images/gameplay.gif)

---

## Descarregar e instalar

Os ficheiros estão na página de **[Releases](https://github.com/filmfer/prince_of_portugal/releases)**.

| Sistema | Ficheiro |
|---|---|
| Mac com Apple Silicon (M1, M2, M3, M4), macOS 11 ou mais recente | `Prince_of_Portugal-…-macOS-AppleSilicon.dmg` |
| Windows 10/11 em PC de 64 bits (Intel/AMD) | `Prince_of_Portugal-…-Windows-x64.exe` |

### Mac

1. Abre o `.dmg` e arrasta **Prince of Portugal** para a pasta **Aplicações**.
2. A app ainda não está registada na Apple. Por isso, da primeira vez o macOS pode dizer que
   ela está danificada e sugerir mover para o Lixo. **Não está danificada.** Abre o Terminal e
   escreve, uma única vez:

   ```sh
   xattr -dr com.apple.quarantine "/Applications/Prince of Portugal.app"
   ```

3. A partir daí, o jogo abre normalmente.

### Windows

Basta abrir o `.exe`; não é preciso instalar nada. Se o Windows mostrar "O Windows protegeu o
seu PC", carrega em **Mais informações** e depois em **Executar mesmo assim**.

---

## Como se joga

### O início

1. **Ecrã de título:** carrega em **Enter**.
2. **Escolhe o teu jogador** ou cria um novo, escrevendo o teu nome.
3. **No mapa do mundo**, escolhe a missão com **← →** e carrega em **Enter**. A caravela navega até lá.
4. **Lê a missão** e carrega em **Enter** para começar.

| Escolher o jogador | O mapa das viagens |
|---|---|
| ![Ecrã de jogadores](docs/images/jogadores.png) | ![Mapa do mundo](docs/images/mapa.png) |

### Teclas

| Tecla | O que faz |
|---|---|
| **← →** (ou A, D) | correr |
| **Shift + ← →** | andar com cuidado (seguro em cima dos espetos) |
| **↑** (ou W) | saltar, trepar a um parapeito, abrir a porta de saída |
| **↑ a correr** | salto longo, para atravessar buracos |
| **↓** (ou S) | agachar |
| **Espaço** (ou Z) | golpe de espada |
| **X** (ou Ctrl) | defender (aparar o golpe do inimigo) |
| **Tab** | ver as tarefas da missão |
| **P** (ou Esc) | pausa |
| **M** | som ligado/desligado |
| **F11** | ecrã inteiro |

### O objetivo

Cada missão tem uma **lista de tarefas**: encontrar objetos, vencer o chefe inimigo,
ajudar aliados… A tarefa seguinte aparece sempre em baixo, no ecrã. Quando estiverem todas
feitas, a **porta de saída** abre-se e brilha. Vai até ela e carrega em **↑**.

### Dicas

- **Escudos = vidas.** Os escudos brancos com a cruz azul, em baixo à esquerda, são as tuas vidas.
  Os escudos vermelhos, à direita, são as do inimigo com quem estás a lutar.
- **Poções:** a vermelha recupera uma vida; a verde dá uma vida extra para sempre.
- **Quedas:** cair um andar não magoa; dois andares tiram uma vida; três são fatais.
- **Espetos e estacas:** se passares a correr, morres. Atravessa-os com **Shift** ou salta por cima.
- **Chão que se desfaz:** algumas lajes tremem e caem pouco depois de as pisares.
- **Portões de ferro:** abrem-se com uma placa escondida no chão. Os portões dourados precisam de chave.
- **Em combate:** quando o inimigo levanta a espada, carrega em **X** para defender e depois
  ataca com **Espaço**. Os chefes defendem-se melhor.
- **Aliados:** os Templários, a Padeira e o cruzado lutam a teu lado.

### Jogadores e recordes

- Cada jogador guarda as **suas** missões completas e o **melhor tempo** de cada uma.
- No mapa, as missões feitas têm um ✓ e mostram o recorde. Se fizeres melhor tempo, aparece **NEW RECORD!**
- No ecrã de jogadores:
  - **N** cria um jogador novo (até 8);
  - **R** apaga o progresso do jogador escolhido;
  - **D** elimina o jogador.

  Para R e D, o jogo pede sempre confirmação.

---

## As 8 missões

| | |
|---|---|
| ![Masmorra de Guimarães](docs/images/m1-masmorra.png) **1. Guimarães, 1128**<br>Preso na masmorra, Afonso recupera a espada, a chave e a bandeira e enfrenta o Conde Fernão Peres de Trava. | ![Combate com o Conde Trava](docs/images/m1-trava.png) **O Conde Trava**<br>O primeiro chefe espera-te na Torre de Menagem. |
| ![Rua da Alfama](docs/images/m2-alfama.png) **2. Lisboa, 1147: o grande cerco**<br>Martim Moniz segura a porta. Atravessa a Alfama, as cisternas e o palácio do Alcaide. | ![Templários em Tomar](docs/images/m3-templarios.png) **3. Tomar, 1190: os Templários**<br>O Mestre Gualdim Pais luta a teu lado contra o cerco almóada. Salva a relíquia e chega à Charola. |
| ![Campo de batalha de Aljubarrota](docs/images/m4-batalha.png) **4. Aljubarrota, 1385**<br>Estacas, covas de lobo e o exército de Castela. Captura o estandarte e vence o campeão castelhano. | ![O forno da Padeira](docs/images/m4-padeira.png) **O Forno da Padeira**<br>Brites de Almeida, de pá do forno na mão, expulsa os castelhanos escondidos no forno. |
| ![Porta do Mar em Ceuta](docs/images/m5-ceuta.png) **5. Ceuta, 1415**<br>Uma subida da praia até ao alto da torre da Almina. | ![Mastro da caravela](docs/images/m6-caravela.png) **6. A Caravela: motim a bordo**<br>Do porão ao cesto da gávea, com o barco a balançar nas ondas. |
| ![Adamastor na tempestade](docs/images/m7-adamastor.png) **7. Cabo das Tormentas, 1488**<br>Chuva, relâmpagos, rajadas de vento e o gigante Adamastor. | ![Muralha dos Mouros em Sintra](docs/images/m8-sintra.png) **8. Lisboa e Sintra, 1147: a missão final**<br>A torre de cerco com os cruzados, depois a serra de Sintra coberta de nevoeiro e o Castelo dos Mouros. |

O jogo termina com a conquista do **Castelo dos Mouros** e um final com a história do primeiro rei.

| Cada missão começa com um briefing | e o jogo acaba ao amanhecer |
|---|---|
| ![Briefing da missão 1](docs/images/briefing.png) | ![Ecrã final](docs/images/fim.png) |

### A história por trás do jogo

| Ano | O que aconteceu |
|---|---|
| **1128** | Na Batalha de São Mamede, perto de Guimarães, o jovem Afonso Henriques vence os nobres do Conde Fernão Peres de Trava e toma o governo do Condado Portucalense. |
| **1147** | Com a ajuda dos cruzados a caminho da Terra Santa, conquista Lisboa após quatro meses de cerco. Diz a lenda que Martim Moniz morreu a segurar uma porta do castelo aberta. Logo a seguir rende-se o Castelo dos Mouros, em Sintra. |
| **1160** | Gualdim Pais, Mestre dos Templários, funda o castelo de Tomar, que em 1190 resiste a um grande cerco almóada. |
| **1385** | Em Aljubarrota, D. João I e Nuno Álvares Pereira vencem o exército de Castela, muito maior. A lenda conta que a padeira Brites de Almeida enfrentou com a pá do forno os soldados escondidos no seu forno. |
| **1415** | Portugal conquista Ceuta, no Norte de África: começa a expansão portuguesa. |
| **1488** | Bartolomeu Dias dobra o sul de África. Um século depois, Luís de Camões imagina as tempestades do cabo como o gigante Adamastor. |

---

## Como foi feito

O jogo foi escrito em **[Rust](https://www.rust-lang.org/)**, com a biblioteca gráfica
**[macroquad](https://macroquad.rs/)**. O mesmo código compila para Mac (Apple Silicon) e Windows (x64 e ARM64).

**Não há um único ficheiro de imagem ou de som no jogo.** Tudo é gerado por código quando o jogo arranca:

- **Personagens:** cada figura é desenhada a partir de "poses" (ângulos de pernas, braços, tronco e espada).
  Depois recebe sombra, luz e contorno, para um aspeto de 16 bits. Os inimigos de cada missão,
  os aliados e o gigante Adamastor vêm do mesmo sistema.
- **Salas:** são escritas como texto. Por exemplo, `____^^___ ___P__` quer dizer chão, espetos, chão,
  um buraco, chão e uma coluna. Um "pintor" transforma esse texto em pedra, estuque com azulejos,
  madeira de navio, céu, mar e nevoeiro, com sombras e luz de tochas.
- **Letras:** um tipo de letra próprio de 5×7 pontos, com acentos portugueses (ã, ç, é…),
  suavizado com o algoritmo EPX.
- **Som e música:** sintetizados em ondas quadradas, como o "beeper" do ZX Spectrum.
- **O carregamento:** imita uma cassete do ZX Spectrum, com riscas coloridas na margem e a imagem
  a aparecer linha a linha, como em 1984.

| O arranque à moda do ZX Spectrum | O Adamastor na tempestade |
|---|---|
| ![Ecrã de carregamento](docs/images/carregamento.png) | ![Adamastor](docs/images/m7-adamastor.png) |

### Testes

`cargo test --release` corre 12 testes automáticos:

- trepar, saltar buracos, espetos, quedas, placas e portões, portões com chave;
- o combate com o chefe de cada missão;
- os jogadores e os recordes;
- um **teste que percorre todas as missões** e confirma que todos os objetos, todos os chefes e a
  saída se conseguem alcançar a partir do início.

### Compilar a partir do código

É preciso o Rust (versão estável): https://rustup.rs

```sh
cargo run --release      # jogar
cargo test --release     # correr os testes
```

| Para | Comando |
|---|---|
| DMG para Mac Apple Silicon | `sh scripts/package_macos.sh` |
| `.exe` para Windows x64 (compilado no Mac) | `sh scripts/build_windows.sh` (precisa de `brew install rustup mingw-w64`) |
| Windows x64 e ARM64 nativos | `cargo build --release --target x86_64-pc-windows-msvc` ou `aarch64-pc-windows-msvc` num PC com Windows |

Os ficheiros ficam na pasta `dist/`. A cada envio para o GitHub, o workflow em
`.github/workflows/build.yml` compila as três versões automaticamente.

### Vídeo de apresentação em 4K

```sh
PRINCE_VIDEO=dist/Prince_of_Portugal_Trailer_4K.mp4 cargo run --release
```

Gera um trailer de 82 segundos em 3840×2160, filmado pelo próprio motor do jogo:
- o cartão da FilMFer – Game Division;
- o carregamento à Spectrum e o título;
- duas cenas de cada missão;
- o mapa e o final.

Tem legendas com a história de cada época e som feito com a música e os efeitos do jogo.
Precisa do `ffmpeg`.

### Organização do código

| Ficheiro | O que contém |
|---|---|
| `src/main.rs` | janela, ecrãs (carregamento, título, jogadores, mapa, briefing, jogo, final) |
| `src/game.rs` | física, trepar, armadilhas, combate, inteligência dos inimigos e aliados, tarefas, testes |
| `src/level.rs` | tipos de chão, salas, objetos, inimigos, tarefas |
| `src/missions.rs` | as 8 missões, com as salas escritas em texto |
| `src/paint.rs` | o "pintor" das salas (pedra, azulejos, madeira, céu, mar, nevoeiro, sombras) |
| `src/render.rs` | o que se mexe: tochas, portões, objetos, personagens, faíscas, chuva, barra de estado |
| `src/sprites.rs` | personagens geradas a partir de poses, objetos, a caravela |
| `src/splash.rs` | imagem de título, mapa do mundo, lista de missões |
| `src/pix.rs` | cores, imagens em memória, o tipo de letra com acentos |
| `src/sound.rs` | efeitos sonoros, música e banda sonora do vídeo |
| `src/profile.rs` | jogadores, missões completas, recordes, ficheiro de gravação |
| `src/video.rs` | o gerador do vídeo em 4K |

Legenda das salas em `missions.rs`:

| Carácter | Significado | Carácter | Significado |
|---|---|---|---|
| `_` | chão | `\|` | portão de ferro |
| `#` | parede | `L` | portão com chave |
| `^` | espetos | `p` | placa no chão |
| `~` | chão que cai | `D` | porta de saída |
| `t` | tocha ou lanterna | `w` | janela |
| `P` | coluna, mastro, lança ou cruzeiro | `b` | barris |
| `o` | forno de pão | | |

Para criar uma missão nova, basta desenhar salas novas nesse ficheiro. Para obter capturas de
todos os ecrãs, corre `PRINCE_AUTOSHOT=<pasta> cargo run --release`.

---

## Criador

Criado por **filmfer** ([@filmfer](https://github.com/filmfer)), **FilMFer – Game Division**.

O jogo é uma **prova de conceito** sem fins comerciais. Os acontecimentos e as figuras históricas
servem de inspiração para uma aventura de fantasia: o jogo mistura épocas e lendas de propósito,
e não é uma obra de história.

## Licença

O código é distribuído sob a **[licença MIT](LICENSE)**: podes usá-lo, copiá-lo, alterá-lo e
distribuí-lo livremente, desde que mantenhas o aviso de copyright e a licença. Tal como o jogo,
é fornecido "tal como está", sem qualquer garantia.

**Prince of Portugal** © 2026 filmfer, FilMFer – Game Division
