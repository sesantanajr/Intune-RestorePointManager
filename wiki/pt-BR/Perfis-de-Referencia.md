[English](Reference-Profiles) · **Português (Brasil)**

# Perfis de referência

Combinações testadas. Configurações não citadas ficam no padrão. A *Proteção do Sistema* fica habilitada com 10 % em todas.

## Padrão: diário ao meio-dia

| Configuração | Valor |
| --- | --- |
| Nome | `Intune - {DATA} {HORA}`, `dd/MM/yyyy`, `HH:mm` |
| Frequência | Diariamente, `12:00` |
| Retenção | 10 |
| Condições | Não criar na bateria; pular se recente 60 min |

Cerca de 10 dias de histórico, um por dia útil. Um bom padrão para dispositivos de escritório. É o perfil usado no [manual passo a passo](Implantacao-no-Intune-Passo-a-Passo).

## Notebooks que viajam

| Configuração | Valor |
| --- | --- |
| Frequência | Diariamente, `10:00`, também a cada inicialização |
| Retenção | 7 |
| Condições | Não criar na bateria; pular se recente 240 min |

Reinícios depois de uma viagem também geram um ponto; o pulo de 4 horas evita vários em sequência.

## Dispositivos com muita mudança (TI, desenvolvedores, laboratórios)

| Configuração | Valor |
| --- | --- |
| Nome | `TI {COMPUTADOR} {DATA} {HORA}` |
| Frequência | A cada 6 horas |
| Retenção | 20 |
| Proteção do Sistema | 15 % |
| Condições | Pular se recente 60 min |

## Mensal, antes do patch

| Configuração | Valor |
| --- | --- |
| Nome | `Antes do patch {DATA}` |
| Frequência | Mensalmente, dia 7, `08:00` (a Patch Tuesday, segunda terça-feira, cai sempre entre os dias 8 e 14) |
| Retenção | 3 |

## Quiosques e dispositivos compartilhados

| Configuração | Valor |
| --- | --- |
| Frequência | A cada inicialização |
| Retenção | 5 |
| Condições | Pular se recente 720 min |

## Implantação em ondas

1. Grupo piloto (2 a 5 dispositivos) por alguns dias: confira [Conferindo um dispositivo](Conferindo-um-Dispositivo).
2. Uma onda com cerca de 10 % do parque por uma semana: acompanhe o espaço em disco e a saída das Correções.
3. Todos.
