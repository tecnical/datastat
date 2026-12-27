FROM python:3.12-slim
RUN apt-get update && apt-get install -y --no-install-recommends time && rm -rf /var/lib/apt/lists/*
RUN pip install --no-cache-dir pandas==3.1.2 numpy==2.5.5 pingouin==0.7.0 pyfixest==0.70.1
