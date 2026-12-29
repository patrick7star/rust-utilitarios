import os, shutil, pathlib, glob, sys

# Apelido para o objeto usado:
Path = pathlib.Path
BASE = Path(os.getenv("HOME"))
COMPLEMENTO = ".config/systemd/user"
REPO_SERVICES = BASE.joinpath(COMPLEMENTO)
NOME = "dimensao-via.service"


def computa_caminho_comum() -> Path:
   "O caminho que está o serviço criado por script."
   REGEX = "./target/debug/build/utilitarios/*/out/dimensao_via_servico*"
   # Acho o binário relacionado ao teste.
   FONTE = list(filter(lambda s: (not s.endswith(".d")),glob.glob(REGEX)))
   
   return Path(FONTE[0]).absolute()

def caminho_da_unidade() -> Path:
   return computa_caminho_comum().parent.joinpath(NOME)

if __name__ == "__main__":
   if "--desinstala" in sys.argv:
      os.system("systemctl --user disable dimensao-via.service")
      print("Serviço '%s' desativado." % NOME)
      os.remove(BASE.joinpath(COMPLEMENTO).joinpath("dimensao-via.service"))
      print("Arquivo removido com sucesso.")
      os.system("systemctl --user daemon-reload")
      print("Repositório do systemctl atualizado.")

   else:
      shutil.copy(caminho_da_unidade(), REPO_SERVICES)
      print("Serviço copiado para o repositório '%s'." % REPO_SERVICES)
      os.system("systemctl --user daemon-reload")
      print("Atualizando tabelas de serviços criados.")
      os.system("systemctl --user enable dimensao-via.service")
      os.system("systemctl --user start dimensao-via.service")
