FROM rocker/r-ver:4.5.1
RUN Rscript -e 'install.packages(c("psych", "jsonlite", "fixest")); library(psych); library(jsonlite); library(fixest); stopifnot(packageVersion("fixest") == "0.13.2")'
