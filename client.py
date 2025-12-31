import requests
import json
url = 'http://127.0.0.1:7878'
headers = {'Content-type': 'application/json; charset=utf-8'}
data = "helo world"
#json_data = json.dumps(data)
response = requests.post(url,headers=headers, data=data)

if response.status_code == 200:
    print('Request was successful.')
    print(response.content)
elif response.status_code == 404:
    print('The requested resource could not be found.')
else:
    print(f'Received status code {response.status_code}')

