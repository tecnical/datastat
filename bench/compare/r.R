# Uso: Rscript r.R <tarefa> <arquivo> <núcleos>
args <- commandArgs(trailingOnly = TRUE)
task <- args[1]
suppressMessages({
  library(data.table)
  library(jsonlite)
  if (task %in% c("alpha", "polychoric")) library(psych)
  if (task == "ols_fe") library(fixest)
})
setDTthreads(as.integer(args[3]))
options(mc.cores = as.integer(args[3]))
if (task == "ols_fe") setFixest_nthreads(as.integer(args[3]))

start <- proc.time()[["elapsed"]]
x <- fread(args[2])
check <- switch(task,
  load_describe = {
    q <- x$quantidade
    c(length(q), mean(q), sd(q), quantile(q))[2]
  },
  group_by = x[, .(.N, sum(quantidade), mean(quantidade), min(quantidade), max(quantidade)), keyby = cidade][cidade == "Natal", V2],
  correlation = cor(x$idade, x$quantidade),
  alpha = suppressWarnings(psych::alpha(as.data.frame(x), check.keys = FALSE))$total$raw_alpha,
  polychoric = suppressWarnings(psych::polychoric(as.data.frame(x)))$rho[1, 2],
  ols_fe = se(feols(y ~ x1 + log(x2) + cat | fe1 + fe2, x, vcov = ~cl, notes = FALSE))[["x1"]]
)
cat(toJSON(list(work = proc.time()[["elapsed"]] - start, check = unname(check)), auto_unbox = TRUE, digits = I(17)), "\n")
