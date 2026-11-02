# Spec 12: Remover Disparos ao Codeberg e Notificar Kombinat no ci.yml

## 1. Contexto e Motivação
A esteira CI (`.forgejo/workflows/ci.yml`) ainda possui disparos manuais via API do Codeberg para o repositório `joaju`. Com o orquestrador `kombinat` (`http://127.0.0.1:4040/api/cascade/dispatch`), tais chamadas legadas ao Codeberg devem ser substituídas pelo dispatch ao Kombinat.

Além disso, a crate deve exportar a constante canônica `pub const VERSION: &str` em `src/lib.rs`.

## 2. Requisitos Técnicos
- Remover o step de dispatch para a API do Codeberg em `.forgejo/workflows/ci.yml`.
- Adicionar o step de notificação ao daemon Kombinat no `.forgejo/workflows/ci.yml`.
- Atualizar `tests/audit_gitops_cascade.sh` para refletir o novo modelo de cascata.
- Exportar `pub const VERSION: &str = env!("CARGO_PKG_VERSION");` em `src/lib.rs`.
- Validar via teste de integração `tests/version_spec.rs`.

## 3. Plano de Testes (DD-TDD)
- Fase 4: Teste comprovadamente falho verificando a existência de `VERSION` e a notificação ao Kombinat.
- Fase 5: Implementação funcional.
- Fase 8: Testes verdes, clippy limpo, `cccp check --strict`.
