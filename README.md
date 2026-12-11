<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:ae967d0751fb14b230e724993d0bc204580e8d026896b7c330aa3a16e2b2467b -->

# Bloco Leve — launcher Android para Minecraft Java

Modificação não oficial do [Zalith Launcher 2](https://github.com/ZalithLauncher/ZalithLauncher2) para iniciar o **Minecraft: Java Edition** no Android. Use sua própria conta e instância do jogo. O APK não inclui o Minecraft.

O código em [rust/launch-core](rust/launch-core) prepara os argumentos da JVM e chama o ponto de entrada do OpenJDK a partir da biblioteca nativa do launcher. A interface Android ainda usa Kotlin e Compose. O app continua usando o instalador de versões, os mods e a entrada de teclado e mouse do projeto original. O perfil inicial para o Moto G14 usa 60% de resolução interna, gráficos rápidos e limite de 30 FPS para novas configurações de jogo.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:a48aaf4b6dcd420bbf60a6ca1f331dcfb03605c074dd2d4e137be9cb0491aab9 -->

## Gerar e instalar o APK

No [GitHub Actions](https://github.com/saviugulosobut/Refazendo-jogo/actions/workflows/apk.yml), abra uma execução concluída de **Gerar APK Android** e baixe o artefato **Bloco-Leve-arm64**. O APK está dentro do arquivo ZIP. Uma nova execução começa a cada alteração na branch `main`; também é possível iniciá-la com **Run workflow**. O artefato fica disponível por 14 dias.

Cada execução do Actions gera uma nova assinatura: para instalar outro APK gerado pelo Actions, pode ser necessário desinstalar a versão anterior. Faça backup dos mundos antes de desinstalar. O APK do Actions inclui login Microsoft somente se o identificador OAuth do seu aplicativo estiver configurado como variável `MOTO_OAUTH_CLIENT_ID` no repositório.


<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:10eb3137dfee043d2c1c9034fbe7a9ef38e1b2037e7ad218531ebd7ad4300a63 -->

Para atualizar uma instalação local, mantenha a mesma chave em `.build/signing/`.

<!-- /coderabbit-ai-generated:v1 -->

Para compilar em Linux, instale JDK 21, Git, Bash, OpenSSL, Android SDK, NDK e Rust:

```bash
sdkmanager 'platforms;android-37.0' 'platforms;android-37.2' 'build-tools;36.0.0' 'build-tools;37.0.0' 'ndk;25.2.9519653'
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
# Com ANDROID_HOME e JAVA_HOME definidos:
bash scripts/build-apk.sh
```

O APK fica em `.build/Bloco-Leve-arm64.apk`. Para configurar o login Microsoft, use o identificador OAuth compatível do seu próprio aplicativo em <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:9708c815b5242521f91f27d7866000e5ae4be8479b653767f4e9a838db2e9bf9 -->

`OAUTH_CLIENT_ID`

<!-- /coderabbit-ai-generated:v1 -->. Sem essa configuração, o APK não configura o login Microsoft. Mods e mundos continuam pertencendo às instâncias do Minecraft; a instalação separada do Bloco Leve não migra automaticamente dados de outro launcher.

## Código fonte e testes

O arquivo [upstream.lock](upstream.lock) fixa a revisão original. Execute `bash scripts/build-apk.sh --prepare` para obter o fonte em `.build/zalith/` com o [patch](patches/bloco-leve.patch) e a cópia do núcleo Rust, sem compilar. O script de build compila a biblioteca Rust antes de montar o APK.

```bash
cargo test --locked --manifest-path rust/launch-core/Cargo.toml
cargo clippy --locked --manifest-path rust/launch-core/Cargo.toml --all-targets -- -D warnings
```

MovTery e colaboradores são os autores do Zalith Launcher 2. Os avisos autorais do projeto original foram preservados; consulte a [licença](LICENSE) e os [termos adicionais do projeto original](https://github.com/ZalithLauncher/ZalithLauncher2/blob/a9d21a810202095b05a5a0817650300d81afd7e2/README_EN_US.md#-license).


<!-- /coderabbit-ai-generated:v1 -->