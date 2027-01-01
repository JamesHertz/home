# TODO: make this thing build itself and then put it together :)

FROM gcr.io/distroless/cc-debian12

WORKDIR /home/home-server
COPY ./target/release/home .

ENTRYPOINT ["./home"]
