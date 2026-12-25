[English](Reference-Profiles) · **Português (Brasil)**

# Perfis de referência

Combinações para começar. Em todas, *Ativar pontos de restauração agendados* está habilitada, e também *Ativar a Proteção do Sistema na unidade do Windows*, com 10%. As configurações que não aparecem aqui ficam não configuradas.

## Dispositivos de escritório

| Configuração | Valor |
| --- | --- |
| Frequência | Diariamente às 12:00 |
| Quantidade máxima | 10 |
| Condições | Não criar na bateria; pular se houve um nos últimos 60 minutos |

Cerca de dez dias para onde voltar. É o perfil do [passo a passo](Implantacao-no-Intune-Passo-a-Passo).

## Notebooks de quem viaja

| Configuração | Valor |
| --- | --- |
| Frequência | Diariamente às 10:00, e também a cada inicialização |
| Quantidade máxima | 10 |
| Espaço livre mínimo | 10 GB |
| Condições | Não criar na bateria; pular se houve um nos últimos 240 minutos |

As quatro horas evitam um ponto para cada vez que o notebook é ligado em um dia corrido.

## TI, desenvolvimento e laboratórios

| Configuração | Valor |
| --- | --- |
| Nome | `{COMPUTADOR} {BUILD} {DATA} {HORA}` |
| Frequência | A cada 6 horas |
| Proteção do Sistema | 15% |
| Quantidade máxima | 20 |
| Idade máxima | 14 dias |

## Quiosques e dispositivos compartilhados

| Configuração | Valor |
| --- | --- |
| Frequência | A cada inicialização |
| Quantidade máxima | 5 |
| Condições | Pular se houve um nos últimos 720 minutos |

## Áreas de trabalho virtuais

| Configuração | Valor |
| --- | --- |
| Frequência | Diariamente à 01:00 |
| Distribuir em um período | 240 minutos |
| Proteção do Sistema | 5% |
| Quantidade máxima | 3 |

Para áreas de trabalho virtuais persistentes. Nas que voltam para uma imagem quando o usuário sai, os pontos não servem para nada.

## Antes das atualizações do mês

| Configuração | Valor |
| --- | --- |
| Nome | `Antes das atualizações {DATA}` |
| Frequência | Mensalmente, dia 7, às 12:00 |
| Quantidade máxima | 3 |

A Microsoft publica as atualizações na segunda terça-feira do mês, que cai sempre entre o dia 8 e o dia 14.

## Antes de uma mudança grande

Deixe o perfil como está e preencha [Criar um ponto de restauração agora](Referencia-das-Politicas#criar-um-ponto-de-restauração-agora-sob-demanda) com o número da mudança, por exemplo `CHG-1042`. Atribua a mudança depois que os dispositivos tiverem criado o ponto: as [Remediations](Opcoes-de-Instalacao-do-Motor#remediations-relatório-e-reparo) mostram o nome dele em cada dispositivo.
