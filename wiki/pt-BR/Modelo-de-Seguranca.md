[English](Security-Model) · **Português (Brasil)**

# Modelo de segurança

| Tema | Desenho |
| --- | --- |
| Identidade | A tarefa e os scripts rodam como `SYSTEM`. Nenhuma credencial de usuário é usada ou guardada. |
| Fonte de configuração | Só `HKLM\SOFTWARE\Policies\...`, gravável por administradores, Intune e GPO. Usuários comuns não alteram a política. |
| Arquivos | `%ProgramData%\Jornada365\RestorePointManager`: dono Administradores; SYSTEM e Administradores com controle total; Usuários com leitura e execução; herança removida. Uma junção ou link simbólico nesse caminho é apagado antes de criar a pasta, então o instalador nunca grava por um caminho redirecionado. |
| Integridade | O instalador confere o SHA-256 do motor depois de gravá-lo. Com Correções, a detecção compara o hash em toda execução e reinstala um motor alterado. |
| Rede | Nenhuma. O motor não baixa nada nem chama serviço algum. |
| Entradas | Todo valor da política é validado (tipo, intervalo, tamanho, formato) e volta ao padrão quando inválido. O nome é limpo de caracteres de controle e cortado em 200 caracteres. |
| Exclusão | A retenção só apaga pontos cujos números de sequência o motor registrou ao criá-los. |
| Configurações do Windows | O limite de 24 horas entre pontos é alterado só durante uma chamada e restaurado em um bloco `finally`. |

## Limites

* **Não é à prova de administradores locais**: um administrador pode parar a tarefa, editar o motor ou apagar pontos. As Correções reparam o motor na próxima execução.
* Os scripts não são assinados. Em ambientes com política de execução `AllSigned`, assine-os com o seu certificado.
* Ponto de restauração não é backup nem controle de segurança: um malware com direitos de administrador pode apagar pontos.
