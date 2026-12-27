FROM rocker/r-ver:4.5.1
RUN apt-get update && apt-get install -y --no-install-recommends time && rm -rf /var/lib/apt/lists/*
RUN Rscript -e 'install.packages(c("psych", "jsonlite", "fixest", "data.table")); library(psych); library(jsonlite); library(fixest); library(data.table); stopifnot(packageVersion("fixest") == "0.13.2")'
