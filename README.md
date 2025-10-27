# EtherWhere - CloudNav APIs

CloudNav is Etherwhere’s proprietary offline GNSS navigation solution. It enables Etherwhere
receiver nodes to capture Satellite measurement information &amp; then process it offline in the
cloud, whereby benefiting from more powerful processing platform &amp; algorithms.
This document describes cloud API REST services.
![EtherWhere SYSTEM DESIGN](./system_design.png)

## Dependency

- PostgreSQL database installed and setup
- The latest version of Rust (this porject uses v1.79.0)

## DB SETUP

- install postgresql.
  - linux
    `sudo apt install postgresql postgresql-contrib`
  - macos
    `brew install postgresql`
- Start postgresql service.
  - linux
    `sudo systemctl start postgresql.service`
  - macos
    `brew services start postgres`
- we're going to run psql. We need to specify which database we're running from. Since there's a pre-created database called postgres, we're going to use that.
  `psql -d postgres`
- create a user, give our user a role to create CREATEDB and create db with name interview
  ```sql
  # replace <_> with your own thing
  CREATE USER <user> WITH ENCRYPTED PASSWORD '<password>';
  ALTER ROLE <user> CREATEDB;
  # again, replace <_> with yours;
  CREATE DATABASE cloudnav;
  GRANT ALL PRIVILEGES ON DATABASE cloudnav TO <user>;
  ALTER DATABASE cloudnav OWNER TO <user>;
  ```
- stop current psql session and start it using new user and database

  ```sql
  \q  # to quit
  psql -d cloudnav -U <user>

  ```

## Running locally

- Install libpq for PostgreSQL
  - linux
  ```
  sudo apt install build-essential
  sudo apt-get install libpq-dev
  ```
  - macos
    ```bash
    brew install libpq
    brew link --force libpq`
    echo 'export PATH="/opt/homebrew/opt/libpq/bin:$PATH"' >> ~/.zshrc
    source ~/.zshrc
    ```
  - windows
    `Who uses windows!!!"
- Install Diesel CLI for database setup
  `cargo install diesel_cli --no-default-features --features postgres`
- In the top-level project directory, run the following command with your connections details:<br/>
  `echo DATABASE_URL=postgres://<username>:<password>@localhost/cloudnav > .env`<br/>
  change this to your postgress url
- Navigate into the infrastructure folder `cd infrastructure` and run the command `diesel migration run`
- Navigate back to top-level project directory and run `cargo run`<br/><br/>
  **_note :do `crago clean` if it show ld: library not found for -lpq_**<br/><br/>
  **_note : for development install `cargo install cargo-watch` and then run `cargo watch -x run`_**<br/><br/>
  **_note : for production install `cargo install cargo-zig` and zig then run the script `./cross-compile.sh`_**<br/><br/>
  **Now You Are Ready to fly with Rocket🚀🚀🚀**

## Deploy on Server

- Execute the script cross-compile.sh. If successful, this will generate a main.tar.gz file.
  **_note : Zig is required for the compilation process._**
- Transfer main.tar.gz to the server using scp and extract it into the ~/cloudnav directory. This will replace the existing files. Ensure that both main and Rocket.toml are present in the ~/cloudnav directory.
- Restart the daemon process by running `sudo systemctl restart cloudnav.service` to deploy the new build.
- Check the status of the service with `sudo systemctl status cloudnav.service`. The output should resemble the following:

```
● cloudnav.service - Etherwhere Cloudnav Service
     Loaded: loaded (/etc/systemd/system/cloudnav.service; disabled; preset: enabled)
     Active: active (running) since Thu 2024-10-17 06:51:56 UTC; 25min ago
   Main PID: 16300 (main)
      Tasks: 2 (limit: 1137)
     Memory: 22.0M
        CPU: 1.420s
     CGroup: /system.slice/cloudnav.service
             └─16300 /home/admin/cloudnav/main
```

**Now You Are your Rocket🚀 is on the clouds ☁️**

## Deploying the Lambda Function

The Lambda function is located in the infrastructure/lambda folder as index.mjs. To deploy or update the Lambda function:

- Navigate to the Lambda function directory:
  ```
  cd infrastructure/lambda
  ```
- Install any required dependencies (if applicable):
  ```
  npm install
  ```
- Zip the Lambda function files:
  ```
  zip -r lambda_function.zip index.mjs node_modules
  ```
- Deploy the updated Lambda function using AWS CLI:
  ```
  aws lambda update-function-code --function-name <your_lambda_function_name> --zip-file fileb://lambda_function.zip
  ```
- Verify the update was successful:
  ```
  aws lambda get-function --function-name <your_lambda_function_name>
  ```

## Project Architecture

This Project follows the Clean Architecture model. Our architecture will follow as such that the:

- API Layer will handle the API requests and act as our route handler.
- Application layer will handle the logic behind the API requests.
- Domain layer will hold our database models and schemas.
- Infrastructure layer will hold our migrations and database connections.
- Shared layer will hold any other models our project will need such as response structures.

```
Folder Structure
.
├── Cargo.lock
├── Cargo.toml
├── api
│   ├── Cargo.toml
│   └── src
│       └── lib.rs
├── application
│   ├── Cargo.toml
│   └── src
│       └── lib.rs
├── domain
│   ├── Cargo.toml
│   └── src
│       └── lib.rs
├── infrastructure
│   ├── Cargo.toml
│   └── src
│       └── lib.rs
└── shared
    ├── Cargo.toml
    └── src
        └── lib.rs
```

## Author

[Goutham S Krishna](https://www.linkedin.com/in/goutham-s-krishna-21ab151a0/)
