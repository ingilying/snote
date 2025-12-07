use base64::prelude::*;
use chrono::{Duration, FixedOffset, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

#[derive(Debug, Serialize, Deserialize)]
pub struct Header {
    alg: String, // algorithm
    typ: String, // type fixed value: JWT
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Payload {
    sub: String,  // subject
    name: String, // jwt name
    exp: i64,     // expired time
}

#[derive(Debug)]
pub struct JWT {
    pub header: Header,
    pub payload: Payload,
    pub secret: String,
}
const CHINA_TIME: FixedOffset = FixedOffset::east_opt(8 * 60 * 60).unwrap();

#[derive(Debug)]
struct InvalidError;
impl std::fmt::Display for InvalidError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid JSON Web Token")
    }
}
impl std::error::Error for InvalidError {}

impl JWT {

    // secret is a 32bit base64 encode secret
    pub fn create(name: String, secret: String) -> JWT {
        JWT {
            header: Header {
                alg: "HS256".to_string(),
                typ: "JWT".to_string(),
            },
            payload: Payload {
                sub: "login".to_string(),
                name,
                exp: {
                    let utc = Utc::now();
                    let real_time = utc.with_timezone(&CHINA_TIME);
                    let expt = real_time + Duration::days(7);
                    expt.timestamp_millis()
                },
            },
            secret: secret,
        }
    }

    // return json web token full string
    pub fn to_string(&self) -> Result<String, Box<dyn std::error::Error>> {
        let header_str = BASE64_URL_SAFE_NO_PAD.encode(serde_json::to_string(&self.header)?);
        let payload_str = BASE64_URL_SAFE_NO_PAD.encode(serde_json::to_string(&self.payload)?);
        let front = format!("{}.{}", header_str, payload_str);
        let secret = BASE64_STANDARD.decode(&self.secret)?;
        let mut mac = Hmac::<Sha256>::new_from_slice(&secret)?;
        mac.update(front.as_bytes());
        let signature = mac.finalize().into_bytes();
        let signature = BASE64_URL_SAFE_NO_PAD.encode(signature);
        Ok(format!("{}.{}", front, signature))
    }

    /*
        verify the jwt is valid and if the exp is out
        if valid return the name,or not return the error 
     */
    pub fn verify(jwt: String, secret: String) -> Result<String, Box<dyn std::error::Error>> {
        let secret = BASE64_STANDARD.decode(&secret)?;
        let items: Vec<&str> = jwt.split('.').collect();
        if items.len() == 3 {
            let header = items[0];
            let payload = items[1];
            let signature = items[2];
            //identify the algorithm
            let header_obj: Header =
                serde_json::from_slice(&(BASE64_URL_SAFE_NO_PAD.decode(header)?))?;
            if !(header_obj.alg == "HS256" && header_obj.typ == "JWT") {
                return Err(Box::new(InvalidError));
            }
            // identify the signature
            let front = format!("{}.{}", header, payload);
            let signature = BASE64_URL_SAFE_NO_PAD.decode(signature)?;
            let mut mac = Hmac::<Sha256>::new_from_slice(&secret)?;
            mac.update(front.as_bytes());
            let sig_ok = match mac.verify_slice(&signature) {
                Ok(_) => true,
                Err(_) => false,
            };
            // identify the time
            if sig_ok {
                let utc = Utc::now();
                let real_time = utc.with_timezone(&CHINA_TIME);
                let payload = BASE64_URL_SAFE_NO_PAD.decode(payload)?;
                let payload = String::from_utf8(payload)?;
                let payload: Payload = serde_json::from_str(&payload)?;
                if real_time.timestamp_millis() < payload.exp {
                    // valid jwt
                    return Ok(payload.name);
                }
            }
        }
        Err(Box::new(InvalidError))
    }
}
