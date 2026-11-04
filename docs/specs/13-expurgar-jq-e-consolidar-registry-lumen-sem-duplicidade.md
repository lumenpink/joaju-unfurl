# Especificação Técnica - Ticket #13
## Expurgar jq e Consolidar Registry lumen Sem Duplicidade

### Contexto
O container de CI padrão (`gambi.2lp.in/lumen/gost-ci-cross:latest`) não contém o utilitário binário `jq`, causando falha de execução (exit code 127) durante a extração de versão no step de notificação do Kombinat. Adicionalmente, a configuração simultânea de múltiplos registries apontando para o mesmo endpoint causa conflitos no cargo, sendo necessário consolidar no registry `lumen` (conforme exigido pela auditoria `tests/audit_gitops_cascade.sh`). Por fim, todos os termos imperialistas devem ser purgados do workflow.

### Objetivos
1. Substituir a invocação de `jq` por one-liner em `python3` nativo no `.forgejo/workflows/ci.yml`.
2. Consolidar o registry exclusivo em `[registries.lumen]` apontando para `sparse+https://gambi.2lp.in/api/packages/lumen/cargo/`.
3. Purgar o termo "Sovereign" substituindo por "Canonical".
4. Garantir fallback para IP de bridge Docker `172.17.0.1:4040` no dispatch ao Kombinat.
5. Adicionar teste automatizado em `tests/version_spec.rs` validando ausência de `jq` e consistência do registry.

### Conclusão e Laudo de Fechamento (Fase 9)
Implementação completada com êxito. Todos os testes unitários, testes de integração de workflow e validações GitOps passaram sem ressalvas.
