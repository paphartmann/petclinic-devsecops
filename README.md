# PetClinic DevSecOps

Implementação em Rust de uma API backend inspirada no Spring PetClinic. O projeto
explora práticas DevSecOps ao longo do ciclo de desenvolvimento.

## API

A API REST organiza as operações em torno de donos, animais e consultas veterinárias.
O modelo de acesso considera dois papéis: funcionários da clínica, que gerenciam os
recursos, e tutores, que podem consultar apenas os próprios dados e animais. A
autenticação é feita pelo endpoint de login; `/health` é público.

| Método | Rota | Papéis autorizados |
| --- | --- | --- |
| `GET` | `/health` | Público |
| `POST` | `/api/auth/login` | Público |
| `GET` | `/api/owners?lastName=` | Funcionário |
| `POST` | `/api/owners` | Funcionário |
| `GET`, `PUT` | `/api/owners/{id}` | Funcionário; tutor, somente os próprios dados |
| `POST` | `/api/owners/{id}/pets` | Funcionário |
| `GET` | `/api/owners/{id}/pets/{petId}` | Funcionário; tutor, somente os próprios animais |
| `GET` | `/api/owners/{id}/pets/{petId}/visits` | Funcionário; tutor, somente os próprios animais |
| `POST` | `/api/owners/{id}/pets/{petId}/visits` | Funcionário |

## Executar

É necessário ter a versão estável do Rust e o Cargo instalados.

```sh
cargo run
```

O servidor Rocket inicia por padrão em `http://127.0.0.1:8000`. Verifique a rota
de saúde com:

```sh
curl http://127.0.0.1:8000/health
```

Para verificar se o projeto compila:

```sh
cargo check
```

## Roadmap

Este roadmap acompanha a evolução planejada da aplicação e do pipeline de segurança.
As caixas indicam o estado atual e podem ser atualizadas conforme o projeto evolui.

### Aplicação e segurança

- [x] Criar repositório público para o projeto.
- [x] Inicializar o projeto Rust e configurar Rocket.
- [x] Registrar as rotas da API listadas acima.
- [x] Implementar a resposta de `GET /health`.
- [ ] Definir requisitos verificáveis de segurança (ASVS) e requisitos de proteção de dados.
- [ ] Criar DFD, aplicar STRIDE e registrar ameaças priorizadas.
- [ ] Registrar decisões arquiteturais em ADRs.
- [ ] Implementar donos com SQLite, migrações, validação de entradas e consultas parametrizadas.
- [ ] Implementar autenticação com Argon2id e JWT de curta duração.
- [ ] Implementar animais e consultas, incluindo validação de dados.
- [ ] Aplicar autorização por papel e posse: tutores só acessam os próprios dados e animais.
- [ ] Adicionar testes funcionais e de autorização para os dois papéis.

### Automação e verificações

- [ ] Configurar Gitleaks para varredura de segredos.
- [ ] Configurar CodeQL, Dependabot e GitHub Actions com permissões mínimas e actions fixadas por commit.
- [ ] Executar ZAP contra a aplicação e adicionar uma especificação OpenAPI para testes direcionados.
- [ ] Adicionar regras Semgrep ou consultas CodeQL para casos não cobertos pelas verificações padrão.
- [ ] Testar a detecção com casos de segurança controlados e registrar os resultados.
- [ ] Avaliar a configuração do repositório com OpenSSF Scorecard.
- [ ] Adotar cargo-deny, gerar SBOM, configurar Clippy restritivo e experimentar fuzzing com cargo-fuzz.

### Operação e implantação

- [ ] Criar imagem mínima de contêiner sem privilégios e ambiente local com Docker Compose.
- [ ] Verificar contêineres e Dockerfiles com Trivy e Hadolint.
- [ ] Adicionar eventos de segurança sem dados pessoais e limitar tentativas de autenticação.
- [ ] Documentar uma política para relato de vulnerabilidades.

### Expansão funcional

- [ ] Adicionar veterinários, especialidades e papéis de administrador e veterinário.

## Tecnologias

- **Linguagem e framework:** Rust estável e Rocket
- **Banco e acesso a dados:** SQLite e sqlx
- **Serialização e validação:** serde e validator
- **Autenticação:** Argon2id e JWT assinado com EdDSA
- **Segurança e automação:** CodeQL, Gitleaks, Dependabot, OWASP ZAP e GitHub Actions
