# Gabarito do fixest para os modelos de dump.php: Rscript reference.R <dir>
suppressMessages({
  library(fixest)
  library(jsonlite)
})
setFixest_notes(FALSE)

dir <- commandArgs(trailingOnly = TRUE)[1]
x <- read.csv(file.path(dir, "panel.csv"), na.strings = "")

fit <- function(formula, data = x, cluster = NULL) {
  m <- feols(formula, data, vcov = if (is.null(cluster)) "iid" else cluster,
             fixef.rm = "singletons")
  table <- coeftable(m)
  names <- sub("^factor\\((\\w+)\\)", "\\1", rownames(table))
  coefficients <- lapply(seq_len(nrow(table)), function(i) unname(table[i, c(1, 2, 4)]))
  list(
    n = m$nobs,
    coefficients = setNames(coefficients, names),
    r2 = unname(r2(m, "r2")),
    adjR2 = unname(r2(m, "ar2")),
    withinR2 = if (length(m$fixef_id)) unname(r2(m, "wr2")) else NULL
  )
}

tarde <- transform(x, turno = relevel(factor(turno), ref = "tarde"))
result <- list(
  simples = fit(aprovado ~ log(renda) + horas + turno),
  colinear = fit(aprovado ~ horas + horas_dobro + turno),
  referencia = fit(aprovado ~ horas + turno, data = tarde),
  agrupado = fit(aprovado ~ horas + turno, cluster = ~bairro),
  fe_nao_aninhado = fit(aprovado ~ log(renda) + horas + turno | escola, cluster = ~bairro),
  fe_e_cluster = fit(aprovado ~ horas + turno | escola, cluster = ~escola),
  fe_combinado = fit(aprovado ~ horas + turno | ano^escola + bairro, cluster = ~escola),
  fe_aninhado_nos_dados = fit(aprovado ~ horas + turno | professor + ano, cluster = ~escola),
  dois_fe_iid = fit(aprovado ~ horas + turno | escola + ano),
  fator = fit(aprovado ~ horas + factor(ano), cluster = ~escola),
  resposta_log = fit(log(renda) ~ horas + turno | escola),
  quadratico = fit(aprovado ~ horas + ano + ano2 | escola, cluster = ~escola)
)
for (network in c("privada", "publica")) {
  result[[paste0("rede_", network)]] <- fit(
    aprovado ~ horas + turno | escola + ano,
    data = subset(x, rede == network), cluster = ~bairro
  )
}
cat("modelos:", length(result), "\n")
write_json(result, file.path(dir, "reference.json"), digits = I(17), auto_unbox = TRUE, null = "null")
