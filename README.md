<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:ae967d0751fb14b230e724993d0bc204580e8d026896b7c330aa3a16e2b2467b -->

# Bloco Leve — launcher Android para Minecraft Java

Modificação não oficial do [Zalith Launcher 2](https://github.com/ZalithLauncher/ZalithLauncher2) para iniciar o **Minecraft: Java Edition** no Android. Use sua própria conta e instância do jogo. O APK não inclui o Minecraft.

O código em [rust/launch-core](rust/launch-core) prepara os argumentos da JVM e chama o ponto de entrada do OpenJDK a partir da biblioteca nativa do launcher. A interface Android ainda usa Kotlin e Compose. O app continua usando o instalador de versões, os mods e a entrada de teclado e mouse do projeto original. O perfil inicial para o Moto G14 usa 60% de resolução interna, gráficos rápidos e limite de 30 FPS para novas configurações de jogo.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:a48aaf4b6dcd420bbf60a6ca1f331dcfb03605c074dd2d4e137be9cb0491aab9 -->

## Gerar e instalar o APK

No [GitHub Actions](https://github.com/saviugulosobut/Refazendo-jogo/actions/workflows/apk.yml), abra uma execução concluída de **Gerar APK Android** e baixe o artefato **Bloco-Leve-arm64**. O APK está dentro do arquivo ZIP. Uma nova execução começa a cada alteração na branch `main`; também é possível iniciá-la com **Run workflow**. O artefato fica disponível por 14 dias.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d589e5c0223491b06f6b7f62bc8500309d6a6ddd1199badd0f2a50f3ddb7f1a5 -->

Cada execução do Actions gera uma nova assinatura: para instalar outro APK gerado pelo Actions, pode ser necessário desinstalar a versão anterior. Faça backup dos mundos antes de desinstalar. Para atualizar uma instalação local, mantenha a mesma chave em `.build/signing/`.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:dda0f066573be3baf57f4cbca0b0f6c378faa52f975a4895b5c997b4fa5397c9 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:1ac96174344691c33fc08924f21985e9b09028969208da20ab01c4789da6c116 -->

## Modo leve no Moto G14

1. Selecione a instância desejada e toque na engrenagem ao lado dela.

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:278f6163da57f1359ef177ae5c9b2ac9aac1732e65f887a0af091fb238b7a4ae -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:45303289753baa68b56451b731efd8acb0955e50a347a7086a9ec4cb27fb581f -->

2. Toque em **Aplicar modo leve** e confirme; volte ao menu antes de iniciar. O perfil usa resolução global de **45%** e reduz distância e efeitos gráficos. Nas versões compatíveis, usa 3 chunks, simulação de 5 chunks, partículas mínimas e limite de 30 FPS; as versões antigas usam a menor distância disponível. Na 26.4, seleciona **OpenGL + MobileGlues**; nas demais, mantém o renderizador e a API escolhidos. Ajuste as opções no jogo se desejar uma imagem mais detalhada.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->
3. O perfil preserva mundos, teclas e mods. Ele modifica as opções gráficas da pasta atual; versões que compartilham a pasta usam o mesmo arquivo. Antes da primeira alteração, o launcher salva `options.txt.bloco26.bak`. Com o jogo fechado, você pode restaurar esse arquivo como `options.txt` e ajustar a API, o renderizador e a resolução nas configurações.

A 26.4 oferece OpenGL. Selecionar OpenGL dispensa a verificação de Vulkan no início; se o modo automático preferir Vulkan e o driver não atender aos requisitos, o launcher tenta OpenGL na 26.4. A opção explícita Vulkan mantém a checagem. O perfil reduz a carga de renderização; o desempenho depende do driver, mundo e mods.

## Mods e pacotes

<!-- /coderabbit-ai-generated:v1 -->

Abra **Downloads → Mods**. O catálogo padrão é o Modrinth. Se uma instância do Minecraft já estiver selecionada, a busca começa com a versão do jogo e, quando suportado pelo catálogo, o carregador dessa instância. Você pode limpar esses filtros para explorar outras versões. Use a instalação rápida para escolher a instância de destino e revisar dependências.

O Modrinth também é o catálogo padrão para modpacks, pacotes de recursos e shaders. O CurseForge continua disponível em compilações que forneçam `CURSEFORGE_API_KEY`. A busca online de mundos depende dele; sem a chave, ainda é possível importar um mundo pelo gerenciador de mundos.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:de42a45d8baf23b84fd165e03e3abdf87568ca58b1716edfb204eba6ec26d74a -->

## Skins e capas offline

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:a9273df164528eeba727df242a118326313a1fd5ef943c0011e06027685f79f7 -->

Em **Contas**, abra o menu da conta offline e escolha **Guarda-roupa**. Selecione uma skin PNG de 64×32 ou 64×64 da galeria e escolha o modelo de braços. Em **Escolher capa do catálogo**, escolha entre 50 capas; na primeira seleção, a textura é baixada dos servidores da Mojang e guardada para uso offline. Os identificadores foram consultados na [Minecraft Wiki](https://minecraft.wiki/w/Cape) em dezembro de 2026.

Você também pode escolher uma capa PNG da galeria (64×32, 64×64 ou resolução proporcional maior, até 4 MB). Confirme para salvar; para retirar, use **Remover capa** e confirme. O catálogo é uma seleção das capas conhecidas e pode não incluir lançamentos posteriores.

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:18b19ffe34ec1710b946dfab2e917d629504d80d594a5654c7e36379ef43583e -->

Contas Microsoft também podem escolher uma capa do catálogo ou da galeria no guarda-roupa. A capa escolhida aparece neste aparelho, inclusive ao entrar em servidores; ela não é adicionada à conta Microsoft e outros jogadores não a recebem. As capas oficiais da conta continuam disponíveis no seletor Microsoft. O catálogo pode não funcionar em versões do jogo que usem uma biblioteca de autenticação modificada.

<!-- /coderabbit-ai-generated:v1 -->

## Entrar com a Microsoft

<!-- /coderabbit-ai-generated:v1 -->

1. Abra **Contas → Adicionar conta → Microsoft**. Caso o APK não tenha um aplicativo configurado, cole o **ID do aplicativo (cliente)**. Esse é o identificador público exibido no portal Microsoft Entra. A senha e os códigos da sua conta ficam no site oficial da Microsoft.
2. Use um aplicativo registrado para [contas Microsoft pessoais](https://learn.microsoft.com/en-us/entra/identity-platform/howto-modify-supported-accounts), com [fluxo de cliente público habilitado para obter um código de dispositivo](https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-device-code) e com acesso autorizado ao login de terceiros do Minecraft Java. O registro de um aplicativo por si só não garante esse acesso.
3. Abra o navegador pelo launcher, cole o código temporário e autorize com a conta que tem o Minecraft Java. Volte ao launcher e aguarde a confirmação do perfil.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:70619503cb98fd8427bfd0fc4bb7657a8f0c156e0957c456a984e5685d378f3a -->

Em **Contas → Adicionar conta → Configurar login Microsoft** você pode corrigir o ID para os próximos logins. Um erro HTTP 400 ao solicitar o código acontece antes de a conta ser autenticada: confira o ID, o suporte a contas pessoais e o fluxo de cliente público. O launcher mostra os códigos de erro enviados pela Microsoft quando disponíveis.

<!-- /coderabbit-ai-generated:v1 --> Se você mantém o repositório, pode pré-configurar o identificador público dos APKs do Actions com a variável `MOTO_OAUTH_CLIENT_ID`. Nenhum segredo do aplicativo é necessário no APK.

<!-- /coderabbit-ai-generated:v1 -->

Para compilar em Linux, instale JDK 21, Git, Bash, OpenSSL, Android SDK, NDK e Rust:

```bash
sdkmanager 'platforms;android-37.0' 'platforms;android-37.2' 'build-tools;36.0.0' 'build-tools;37.0.0' 'ndk;25.2.9519653'
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
# Com ANDROID_HOME e JAVA_HOME definidos:
bash scripts/build-apk.sh
```

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:55643b1059c54ca8dea4800a3430887dea37a2958d988c3d7d428c7e65ae41c5 -->

O APK fica em `.build/Bloco-Leve-arm64.apk`. Para incluir um identificador padrão no build local, defina `OAUTH_CLIENT_ID` com o ID público do seu aplicativo Microsoft. Os mundos e mods pertencem às instâncias do Minecraft; o Bloco Leve não migra automaticamente dados de outro launcher.

<!-- /coderabbit-ai-generated:v1 -->

## Código fonte e testes

O arquivo [upstream.lock](upstream.lock) fixa a revisão original. Execute `bash scripts/build-apk.sh --prepare` para obter o fonte em `.build/zalith/` com o [patch](patches/bloco-leve.patch) e a cópia do núcleo Rust, sem compilar. O script de build compila a biblioteca Rust antes de montar o APK.

```bash
cargo test --locked --manifest-path rust/launch-core/Cargo.toml
cargo clippy --locked --manifest-path rust/launch-core/Cargo.toml --all-targets -- -D warnings
```

MovTery e colaboradores são os autores do Zalith Launcher 2. Os avisos autorais do projeto original foram preservados; consulte a [licença](LICENSE) e os [termos adicionais do projeto original](https://github.com/ZalithLauncher/ZalithLauncher2/blob/a9d21a810202095b05a5a0817650300d81afd7e2/README_EN_US.md#-license).


<!-- /coderabbit-ai-generated:v1 -->