# Desempenho no Moto G14

Na engrenagem da instância há três perfis e o botão **Instalar mods de desempenho** (Fabric, com isolamento de versão ativado).

| Perfil | Resolução | Chunks | Limite | RAM 4 GB / 6 GB+ |
|---|---|---|---|---|
| Batata | 35% | 2 | 60 | 1024 / 1536 MB |
| Equilibrado | 55% | 4 | 60 | 1280 / 2048 MB |
| Bonito | 75% | 6 | 60 | 1536 / 2560 MB |

A resolução vale para todas as instâncias. O renderizador passa a ser o MobileGlues.

Tema: preto e vermelho escuro. Imagem de fundo: Configurações → Launcher → Fundo.

## Argumentos da JVM (só se você não tiver escrito os seus)

- `UseG1GC` e `MaxGCPauseMillis=40`: coletor com pausas-alvo curtas.
- `ParallelGCThreads=3` e `ConcGCThreads=1`: a coleta disputa menos os 2 núcleos fortes.
- `ParallelRefProcEnabled`: processa referências em paralelo.
- `DisableExplicitGC`: ignora `System.gc()` chamado por mods.
- `G1NewSizePercent=20` (exige `UnlockExperimentalVMOptions`): mais espaço para objetos temporários.

## Medir antes e depois

1. Mesmo mundo, mesma posição e direção (anote X/Y/Z e o ângulo no F3), `/time set noon` e `/weather clear`.
2. Limite de FPS em Ilimitado e VSync desligado nas duas medições.
3. Espere 60 segundos e anote o FPS cinco vezes, a cada 5 segundos. Use a média e anote o pior valor.
4. Mude uma coisa por vez, deixe o celular esfriar e não carregue durante o teste.
