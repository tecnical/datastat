# Gabarito em R para os CSVs de generate.php: Rscript reference.R <dir>
suppressMessages({
  library(psych)
  library(jsonlite)
})

dir <- commandArgs(trailingOnly = TRUE)[1]
result <- list()
for (name in c("likert", "uneven", "small")) {
  cat("==", name, "\n")
  x <- read.csv(file.path(dir, paste0(name, ".csv")))
  poly <- withCallingHandlers(
    polychoric(x),
    warning = function(w) cat("aviso:", conditionMessage(w), "\n"),
    message = function(m) cat("mensagem:", conditionMessage(m))
  )
  raw <- polychoric(x, smooth = FALSE)$rho
  cat("menor autovalor sem suavização:", min(eigen(raw, symmetric = TRUE)$values), "\n")
  result[[name]] <- list(
    pearson = unname(cor(x, use = "pairwise.complete.obs")),
    alpha = suppressWarnings(psych::alpha(x, check.keys = FALSE))$total$raw_alpha,
    polychoric = unname(poly$rho),
    polychoric_raw = unname(raw)
  )
}
write_json(result, file.path(dir, "reference.json"), digits = I(17), auto_unbox = TRUE)
