package
{
   import com.nitrome.engine.HiddenInt;
   import com.nitrome.game.SoundManager;
   import com.nitrome.game.Transition;
   import com.nitrome.util.MD5;
   import flash.display.MovieClip;
   import flash.net.SharedObject;
   
   public class NitromeGame
   {
      
      private static var _level_id:String;
      
      private static var _total_levels:int;
      
      private static var _url:String;
      
      public static var timeline:MovieClip;
      
      private static var _game_id:String;
      
      private static var _level_score:HiddenInt;
      
      public static var transition:Transition;
      
      public static var sound_manager:SoundManager;
      
      private static var _selected_level:HiddenInt;
      
      private static var _leading_zero:Boolean = true;
      
      private static var _time_based:Boolean = false;
      
      private static var ar_1:Array = new Array("a","b","c","d","e","f","g","h","i","j","k","l","m","n","o","p","q","r","s","t","u","v","w","x","y","z","/",":",".","_","1","2","3","4","5","6","7","8","9","0","-");
      
      private static var ar_2:Array = new Array("_","7","c","2","l","r","a","h","i",".","g","m","v","1","b","q","3","z","w","o","u","t","s","0","d","f","8","n","5","k",":","j","p","/","4","6","e","9","y","x","-");
      
      private static var ar_key:String = "ctdngevfaqki8_lb:psoj90ux127hm/4w5y3rz.6-";
      
      private static var adj:Number = 1.75;
      
      private static var ff:Array = new Array();
      
      public static var bonus:Object = new Object();
      
      public static const NITROME_URL:Array = new Array("http://www.nitrome.com/","http://cdn.nitrome.com/","http://www.nitrome.co.uk/","http://www.nitrome.net/","http://www.nitromegames.com/","http://www.nitromegames.co.uk/","http://www.nitrome-games.com/","http://www.nitrome-games.co.uk/","http://www.nitromeimages.com/");
      
      private static const CANDYSTAND_URL:Array = new Array("http://www.candystand.com/","http://candystand.com/");
      
      private static const MINICLIP_URL:Array = new Array("http://www.miniclip.com/","http://miniclip.com/");
      
      private static const DOMAINS:Array = new Array(".nitrome.com/",".miniclip.com/",".candystand.com/");
      
      public static const NITROME:uint = 0;
      
      public static const MINICLIP:uint = 1;
      
      public static const CANDYSTAND:uint = 2;
      
      public static const SUBMIT_URL:String = "http://www.nitrome.com/php/submit_score.php";
      
      public static const RETRIEVE_URL:String = "http://www.nitrome.com/php/retrieve_scores.php";
      
      public static const POPUP_HOLDER_FRAME:int = 10;
      
      public static var global:Object = new Object();
      
      public function NitromeGame()
      {
         super();
      }
      
      public static function setLastSavedScore(param1:int, param2:int = 1) : void
      {
         var _loc3_:String = "so_" + game_id + String(param2);
         var _loc4_:SharedObject = SharedObject.getLocal(_loc3_);
         _loc4_.data.last_saved_score = param1;
         _loc4_.flush();
         _loc4_.close();
      }
      
      public static function lockAllLevels(param1:int = 1) : void
      {
         var _loc5_:int = 0;
         var _loc2_:String = "so_" + game_id + param1;
         var _loc3_:SharedObject = SharedObject.getLocal(_loc2_);
         var _loc4_:Array = new Array(total_levels);
         _loc5_ = 0;
         while(_loc5_ < _loc4_.length)
         {
            _loc4_[_loc5_] = 0;
            _loc5_++;
         }
         _loc4_[0] = 1;
         _loc3_.data.levels_unlocked = _loc4_;
         _loc3_.flush();
         _loc3_.close();
      }
      
      public static function get time_based() : Boolean
      {
         return _time_based;
      }
      
      public static function get game_id() : String
      {
         return _game_id;
      }
      
      public static function set leading_zero(param1:Boolean) : void
      {
         _leading_zero = param1;
      }
      
      public static function set sfx(param1:Boolean) : void
      {
         var _loc2_:String = "so_" + game_id;
         var _loc3_:SharedObject = SharedObject.getLocal(_loc2_);
         _loc3_.data.sfxon = param1;
         _loc3_.flush();
         _loc3_.close();
      }
      
      public static function unlockAllLevels(param1:int = 1) : void
      {
         var _loc5_:int = 0;
         var _loc2_:String = "so_" + game_id + param1;
         var _loc3_:SharedObject = SharedObject.getLocal(_loc2_);
         var _loc4_:Array = new Array(total_levels);
         _loc5_ = 0;
         while(_loc5_ < _loc4_.length)
         {
            _loc4_[_loc5_] = 1;
            _loc5_++;
         }
         _loc3_.data.levels_unlocked = _loc4_;
         _loc3_.flush();
         _loc3_.close();
      }
      
      private static function decryptString(param1:String, param2:String) : String
      {
         var _loc6_:* = undefined;
         var _loc7_:int = 0;
         var _loc8_:int = 0;
         var _loc9_:Number = NaN;
         var _loc10_:int = 0;
         var _loc11_:String = null;
         adj = 1.75;
         ff = convertKey(param1);
         var _loc3_:String = "";
         var _loc4_:Number = 0;
         var _loc5_:int = 0;
         while(_loc5_ < param2.length)
         {
            _loc6_ = param2.substr(_loc5_,1);
            _loc8_ = 0;
            while(_loc8_ < ar_2.length)
            {
               if(ar_2[_loc8_] == _loc6_)
               {
                  _loc7_ = _loc8_;
                  break;
               }
               _loc8_++;
            }
            adj = applyFudgeFactor();
            _loc9_ = _loc4_ + adj;
            _loc10_ = _loc7_ - Math.round(_loc9_);
            _loc10_ = checkRange(_loc10_);
            _loc4_ = _loc9_ + _loc7_;
            _loc11_ = ar_1[_loc10_];
            _loc3_ += _loc11_;
            _loc5_++;
         }
         return _loc3_;
      }
      
      public static function init(param1:MovieClip, param2:String, param3:String, param4:Number) : void
      {
         timeline = param1;
         _url = param1.loaderInfo.url;
         _level_id = param3;
         _total_levels = param4;
         _game_id = param2.toLowerCase();
         _selected_level = new HiddenInt(1);
         _level_score = new HiddenInt();
      }
      
      public static function displayNextButton(param1:String) : Boolean
      {
         var _loc2_:Array = param1.split("|");
         var _loc3_:String = _loc2_[10];
         if(_loc3_ == "1")
         {
            return true;
         }
         if(_loc3_ == "0")
         {
            return false;
         }
         return false;
      }
      
      public static function get level_score() : int
      {
         return _level_score.value;
      }
      
      public static function get sfx() : Boolean
      {
         var _loc4_:* = undefined;
         var _loc1_:String = "so_" + game_id;
         var _loc2_:SharedObject = SharedObject.getLocal(_loc1_);
         var _loc3_:Boolean = false;
         var _loc5_:int = 0;
         var _loc6_:* = _loc2_.data;
         for each(_loc4_ in _loc6_)
         {
            _loc3_ = true;
         }
         if(_loc3_)
         {
            if(_loc2_.data.sfxon != undefined)
            {
               return _loc2_.data.sfxon;
            }
            return true;
         }
         return true;
      }
      
      public static function getScoreData(param1:int, param2:String) : String
      {
         var _loc3_:String = String(param1) + "_" + game_id + "_" + param2.toLowerCase();
         trace("encrypting: " + _loc3_);
         var _loc4_:String = encryptString(ar_key,_loc3_);
         trace("encrypted: " + _loc4_);
         trace("decrypted: " + decryptString(ar_key,_loc4_));
         return _loc4_;
      }
      
      public static function getTotalScore(param1:int = 1) : int
      {
         var _loc5_:* = undefined;
         var _loc6_:int = 0;
         var _loc7_:int = 0;
         var _loc2_:String = "so_" + game_id + String(param1);
         var _loc3_:SharedObject = SharedObject.getLocal(_loc2_);
         var _loc4_:Boolean = false;
         var _loc8_:int = 0;
         var _loc9_:* = _loc3_.data;
         for each(_loc5_ in _loc9_)
         {
            _loc4_ = true;
         }
         if(!_loc4_)
         {
            return 0;
         }
         if(_loc3_.data.level_scores == undefined)
         {
            return 0;
         }
         _loc6_ = 0;
         _loc7_ = 0;
         while(_loc7_ < _loc3_.data.level_scores.length)
         {
            if(_loc3_.data.level_scores[_loc7_] != undefined && !isNaN(_loc3_.data.level_scores[_loc7_]))
            {
               _loc6_ += _loc3_.data.level_scores[_loc7_];
            }
            _loc7_++;
         }
         return _loc6_;
      }
      
      private static function convertKey(param1:String) : Array
      {
         var _loc5_:String = null;
         var _loc6_:int = 0;
         var _loc7_:int = 0;
         var _loc2_:Array = new Array();
         _loc2_.push(param1.length);
         var _loc3_:int = 0;
         var _loc4_:int = 0;
         while(_loc4_ < param1.length)
         {
            _loc5_ = param1.substr(_loc4_,1);
            _loc7_ = 0;
            while(_loc7_ < ar_1.length)
            {
               if(ar_1[_loc7_] == _loc5_)
               {
                  _loc6_ = _loc7_;
                  break;
               }
               _loc7_++;
            }
            _loc2_.push(_loc6_);
            _loc3_ += _loc6_;
            _loc4_++;
         }
         _loc2_.push(_loc3_);
         return _loc2_;
      }
      
      private static function checkRange(param1:int) : int
      {
         param1 = Math.round(param1);
         var _loc2_:int = int(ar_1.length);
         while(param1 >= _loc2_)
         {
            param1 -= _loc2_;
         }
         while(param1 < 0)
         {
            param1 += _loc2_;
         }
         return param1;
      }
      
      public static function set time_based(param1:Boolean) : void
      {
         _time_based = param1;
      }
      
      public static function getSwfPath() : String
      {
         var _loc1_:String = url;
         var _loc2_:* = _loc1_.length;
         while(_loc2_ >= 0)
         {
            if(_loc1_.charAt(_loc2_) == "/")
            {
               _loc1_ = _loc1_.slice(0,_loc2_ + 1);
               break;
            }
            _loc2_--;
         }
         return _loc1_;
      }
      
      public static function get music() : Boolean
      {
         var _loc4_:* = undefined;
         var _loc1_:String = "so_" + game_id;
         var _loc2_:SharedObject = SharedObject.getLocal(_loc1_);
         var _loc3_:Boolean = false;
         var _loc5_:int = 0;
         var _loc6_:* = _loc2_.data;
         for each(_loc4_ in _loc6_)
         {
            _loc3_ = true;
         }
         if(_loc3_)
         {
            if(_loc2_.data.musicon != undefined)
            {
               return _loc2_.data.musicon;
            }
            return true;
         }
         return true;
      }
      
      public static function set level_score(param1:int) : void
      {
         _level_score.value = param1;
      }
      
      public static function get level_id() : String
      {
         return _level_id;
      }
      
      public static function setLevelUnlocked(param1:int, param2:int = 1) : void
      {
         var _loc6_:* = undefined;
         var _loc7_:Array = null;
         var _loc8_:int = 0;
         var _loc3_:String = "so_" + game_id + param2;
         var _loc4_:SharedObject = SharedObject.getLocal(_loc3_);
         var _loc5_:Boolean = false;
         var _loc9_:int = 0;
         var _loc10_:* = _loc4_.data;
         for each(_loc6_ in _loc10_)
         {
            _loc5_ = true;
         }
         _loc7_ = new Array(total_levels);
         if(!_loc5_)
         {
            _loc8_ = 0;
            while(_loc8_ < _loc7_.length)
            {
               _loc7_[_loc8_] = 0;
               _loc8_++;
            }
            _loc7_[0] = 1;
         }
         else if(_loc4_.data.levels_unlocked == undefined)
         {
            _loc8_ = 0;
            while(_loc8_ < _loc7_.length)
            {
               _loc7_[_loc8_] = 0;
               _loc8_++;
            }
            _loc7_[0] = 1;
         }
         else
         {
            _loc7_ = _loc4_.data.levels_unlocked;
         }
         _loc7_[param1 - 1] = 1;
         _loc4_.data.levels_unlocked = _loc7_;
         _loc4_.flush();
         _loc4_.close();
      }
      
      public static function get total_levels() : int
      {
         return _total_levels;
      }
      
      public static function isAtURL(... rest) : Boolean
      {
         var _loc3_:Array = null;
         var _loc4_:int = 0;
         var _loc5_:String = null;
         if(rest.length == 0)
         {
            rest.push(NITROME_URL);
         }
         var _loc2_:int = 0;
         while(_loc2_ < rest.length)
         {
            _loc3_ = rest[_loc2_];
            _loc4_ = 0;
            while(_loc4_ < _loc3_.length)
            {
               _loc5_ = _loc3_[_loc4_];
               if(url.substr(0,_loc5_.length) == _loc5_)
               {
                  return true;
               }
               _loc4_++;
            }
            _loc2_++;
         }
         return false;
      }
      
      private static function encryptString(param1:String, param2:String) : String
      {
         var _loc6_:String = null;
         var _loc7_:int = 0;
         var _loc8_:int = 0;
         var _loc9_:Number = NaN;
         var _loc10_:int = 0;
         var _loc11_:String = null;
         adj = 1.75;
         ff = convertKey(param1);
         var _loc3_:String = "";
         var _loc4_:Number = 0;
         var _loc5_:int = 0;
         while(_loc5_ < param2.length)
         {
            _loc6_ = param2.substr(_loc5_,1);
            _loc8_ = 0;
            while(_loc8_ < ar_1.length)
            {
               if(ar_1[_loc8_] == _loc6_)
               {
                  _loc7_ = _loc8_;
                  break;
               }
               _loc8_++;
            }
            adj = applyFudgeFactor();
            _loc9_ = _loc4_ + adj;
            _loc10_ = Math.round(_loc9_) + _loc7_;
            _loc10_ = checkRange(_loc10_);
            _loc4_ = _loc9_ + _loc10_;
            _loc11_ = ar_2[_loc10_];
            _loc3_ += _loc11_;
            _loc5_++;
         }
         return _loc3_;
      }
      
      public static function set selected_level(param1:int) : void
      {
         _selected_level.value = param1;
      }
      
      public static function get leading_zero() : Boolean
      {
         return _leading_zero;
      }
      
      public static function getLevelScore(param1:int, param2:int = 1) : int
      {
         var _loc6_:* = undefined;
         var _loc3_:String = "so_" + game_id + String(param2);
         var _loc4_:SharedObject = SharedObject.getLocal(_loc3_);
         var _loc5_:Boolean = false;
         var _loc7_:int = 0;
         var _loc8_:* = _loc4_.data;
         for each(_loc6_ in _loc8_)
         {
            _loc5_ = true;
         }
         if(!_loc5_)
         {
            return 0;
         }
         if(_loc4_.data.level_scores == undefined)
         {
            return 0;
         }
         if(_loc4_.data.level_scores[param1] == undefined)
         {
            return 0;
         }
         return _loc4_.data.level_scores[param1];
      }
      
      public static function getLevelUnlocked(param1:int, param2:int = 1) : Boolean
      {
         var _loc6_:* = undefined;
         var _loc7_:Array = null;
         var _loc8_:int = 0;
         var _loc3_:String = "so_" + game_id + param2;
         var _loc4_:SharedObject = SharedObject.getLocal(_loc3_);
         var _loc5_:Boolean = false;
         var _loc9_:int = 0;
         var _loc10_:* = _loc4_.data;
         for each(_loc6_ in _loc10_)
         {
            _loc5_ = true;
         }
         _loc7_ = new Array(total_levels);
         if(!_loc5_)
         {
            _loc8_ = 0;
            while(_loc8_ < _loc7_.length)
            {
               _loc7_[_loc8_] = 0;
               _loc8_++;
            }
            _loc7_[0] = 1;
            _loc4_.data.levels_unlocked = _loc7_;
            _loc4_.flush();
            _loc4_.close();
            if(param1 == 1)
            {
               return true;
            }
            return false;
         }
         if(_loc4_.data.levels_unlocked == undefined)
         {
            _loc8_ = 0;
            while(_loc8_ < _loc7_.length)
            {
               _loc7_[_loc8_] = 0;
               _loc8_++;
            }
            _loc7_[0] = 1;
            _loc4_.data.levels_unlocked = _loc7_;
            _loc4_.flush();
            _loc4_.close();
            if(param1 == 1)
            {
               return true;
            }
            return false;
         }
         if(_loc4_.data.levels_unlocked[param1 - 1] == 1)
         {
            return true;
         }
         if(_loc4_.data.levels_unlocked[param1 - 1] == 0)
         {
            return false;
         }
         return false;
      }
      
      public static function displayPreviousButton(param1:String) : Boolean
      {
         var _loc2_:Array = param1.split("|");
         var _loc3_:String = _loc2_[11];
         if(_loc3_ == "1")
         {
            return true;
         }
         if(_loc3_ == "0")
         {
            return false;
         }
         return false;
      }
      
      public static function set music(param1:Boolean) : void
      {
         var _loc2_:String = "so_" + game_id;
         var _loc3_:SharedObject = SharedObject.getLocal(_loc2_);
         _loc3_.data.musicon = param1;
         _loc3_.flush();
         _loc3_.close();
      }
      
      public static function get selected_level() : int
      {
         return _selected_level.value;
      }
      
      public static function setLevelScore(param1:int, param2:int, param3:int = 1) : void
      {
         var _loc7_:* = undefined;
         var _loc4_:String = "so_" + game_id + param3;
         var _loc5_:SharedObject = SharedObject.getLocal(_loc4_);
         var _loc6_:Boolean = false;
         var _loc8_:int = 0;
         var _loc9_:* = _loc5_.data;
         for each(_loc7_ in _loc9_)
         {
            _loc6_ = true;
         }
         if(!_loc6_)
         {
            _loc5_.data.level_scores = new Array();
            _loc5_.data.level_scores[param2] = param1;
         }
         else if(_loc5_.data.level_scores == undefined)
         {
            _loc5_.data.level_scores = new Array();
            _loc5_.data.level_scores[param2] = param1;
         }
         else
         {
            _loc5_.data.level_scores[param2] = param1;
         }
         _loc5_.flush();
         _loc5_.close();
      }
      
      private static function applyFudgeFactor() : Number
      {
         var _loc1_:Number = Number(ff.shift());
         _loc1_ += adj;
         ff.push(_loc1_);
         return _loc1_;
      }
      
      public static function getHighScoreLine(param1:String, param2:int) : Object
      {
         var _loc5_:Array = null;
         var _loc6_:Object = null;
         var _loc3_:Array = param1.split("|");
         var _loc4_:String = _loc3_[param2 - 1];
         if(_loc4_ == "0" || _loc4_ == "1" || _loc4_ == null || _loc4_ == "")
         {
            return null;
         }
         _loc5_ = _loc4_.split("_");
         if(_loc5_[1] == "n" || _loc5_[2] == "n")
         {
            return null;
         }
         _loc6_ = new Object();
         _loc6_.username = _loc5_[2];
         _loc6_.score = _loc5_[1];
         _loc6_.rank = _loc5_[0];
         return _loc6_;
      }
      
      public static function get url() : String
      {
         return _url;
      }
      
      public static function getLastSavedScore(param1:int = 1) : int
      {
         var _loc5_:* = undefined;
         var _loc2_:String = "so_" + game_id + String(param1);
         var _loc3_:SharedObject = SharedObject.getLocal(_loc2_);
         var _loc4_:Boolean = false;
         var _loc6_:int = 0;
         var _loc7_:* = _loc3_.data;
         for each(_loc5_ in _loc7_)
         {
            _loc4_ = true;
         }
         if(!_loc4_)
         {
            return 0;
         }
         if(_loc3_.data.last_saved_score == undefined)
         {
            return 0;
         }
         return _loc3_.data.last_saved_score;
      }
      
      public static function getLevelName(param1:Number, param2:String = ".xml") : String
      {
         var _loc3_:MD5 = new MD5();
         var _loc4_:String = "";
         if(leading_zero)
         {
            if(param1 < 10)
            {
               _loc4_ = "0";
            }
         }
         var _loc5_:String = _loc3_.hash(String(level_id + _loc4_ + param1));
         return _loc5_ + param2;
      }
   }
}

