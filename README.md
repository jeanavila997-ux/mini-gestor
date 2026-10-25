# Mini Gestor - Backend em Rust

Sistema de gestão de projetos com dashboard, etapas (stages), chat em tempo real (WebSocket) usando Axum + SQLx + PostgreSQL.

## Estrutura

- `src/`: código fonte modular (config, state, models, handlers, routes)
- `migrations/`: SQL inicial
- Endpoints: projetos, etapas, dashboard, chat + WS

## Como rodar

1. Instale Rust e PostgreSQL.
2. Copie `.env.example` para `.env` e ajuste `DATABASE_URL`.
3. Crie o banco: `createdb mini_gestor`
4. Instale SQLx CLI: 
   ```
   cargo install sqlx-cli --no-default-features --features rustls,postgres
   ```
5. Rode migrations: `sqlx migrate run`
6. Inicie: `cargo run`

API em http://localhost:3000

## Próximos passos

- Autenticação (JWT ou session)
- Controle de permissões por role/projeto
- Frontend (React/TS sugerido)
- Checklist items handlers
- Activity logs

**Explicação para Humanos:**

Isso é o "esqueleto" do aplicativo. Pense nele como a fundação de uma casa: as paredes (rotas), os cômodos (handlers), e o armário de dados (PostgreSQL). 

O chat funciona em tempo real graças a um "rádio interno" (broadcast channel) que avisa todos conectados na sala quando alguém manda mensagem. 

Quer que eu monte a versão completa automatizada agora? (frontend, auth, Docker, etc.)