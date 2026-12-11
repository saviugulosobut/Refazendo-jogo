<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:432beb1d0d8250bd72539ea337150eb199b75bab57429fc146cf5cd426e1ddcb -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:633d9a62cc208b5e3092219fc661527c86fde8c2749f250ffafa576ad68cda5d -->

# Bloco Leve — Edição Rust

Um jogo voxel em primeira pessoa, com uma ilha gerada pelo jogo e sete tipos de blocos para construir. O terreno, a física, o inventário, o salvamento e a renderização são feitos em Rust. A versão web executa o mesmo jogo em WebAssembly e usa JavaScript apenas para conectar o programa ao navegador.

Esta é uma reimplementação independente. Mundos e mods do Minecraft não são compatíveis.

## Jogar

No navegador, clique em **Jogar agora** ou pressione **Enter**. Use teclado e mouse; no celular, conecte esses periféricos. Se o navegador não capturar o mouse dentro do Preview, abra o jogo em uma aba separada ou mova o cursor dentro da área do jogo.

| Controle | Ação |
| --- | --- |
| WASD ou setas | Andar |
| Mouse | Olhar |
| Espaço / Shift esquerdo | Pular / correr |
| Botão esquerdo / direito | Quebrar / colocar bloco |
| 1 a 7 ou roda do mouse | Escolher bloco |
| Esc ou E | Pausar |
| R | Voltar ao ponto inicial |

As alterações são salvas a cada edição. No navegador, o salvamento fica no armazenamento local daquele endereço. No programa nativo, fica em `.bloco-leve-world` na pasta de execução.

## Executar o projeto

Com Rust estável (1.88 ou superior) e Cargo instalados, rode a versão nativa:

```bash
cargo run --locked --release
```

Para jogar no navegador, instale também Python 3 e o alvo WebAssembly:

```bash
rustup target add wasm32-unknown-unknown
bash scripts/preview.sh
```

Abra **http://localhost:4173**. Use `bash scripts/build-web.sh` se quiser gerar apenas os arquivos estáticos em `dist/`. Sirva essa pasta por HTTP em vez de abrir o HTML diretamente do disco.

## Validação

```bash
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

A versão nativa desenha somente faces expostas dos blocos próximos e atualiza apenas as regiões afetadas por uma edição. A versão web renderiza a cena em Rust via Canvas 2D, sem depender de WebGL, e reutiliza a imagem enquanto a câmera e o mundo estão parados.

<!-- /coderabbit-ai-generated:v1 -->


<!-- /coderabbit-ai-generated:v1 -->