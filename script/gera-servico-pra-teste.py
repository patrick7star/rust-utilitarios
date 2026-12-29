import os, glob, pathlib

# Apelidando objeto...
BASE = os.getenv("CODES")
Path = pathlib.Path
REGEX = "./target/debug/build/utilitarios/*/out/dimensao_via_servico*"
# Acho o binário relacionado ao teste.
FONTE = list(filter(lambda s: (not s.endswith(".d")),glob.glob(REGEX)))
FONTE = Path(FONTE[0]).absolute()
NOME = "dimensao-via.service"
CAMINHO = FONTE.parent.joinpath(NOME)
destino = open(CAMINHO, "wt")

print("Caminho do executável:", FONTE)
print("Caminho formado:", CAMINHO)
print("""
      \r[Unit]
      \rDescription=Inicia o testes dimensao-via-servico

      \r[Service]
      \rType=oneshot
      \rExecStart={}

      \r[Install]
      \rWantedBy=basic.target
""".format(FONTE), file=destino)
destino.close()
print("Criação de unidade de serviço criado com sucesso.")
