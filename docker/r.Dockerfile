FROM rocker/r-ver:4.5.1
RUN Rscript -e 'install.packages(c("psych", "jsonlite")); library(psych); library(jsonlite)'
