package com.nitrome.game
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class SoundManagerSuper extends MovieClip
   {
      
      public static const NO_MUSIC:int = -1;
      
      protected var transforms:Array = new Array();
      
      protected var fade_from:int;
      
      protected var channels:Array = new Array();
      
      public var music_type:int;
      
      protected var _sfx:Boolean = true;
      
      protected var volumes:Array = new Array();
      
      protected var music_sounds:Array = new Array();
      
      protected const CROSS_FADE_SPEED:Number = 0.05;
      
      protected var _music:Boolean = true;
      
      public var fading:Boolean = false;
      
      protected var sound_clips:Array = new Array();
      
      public function SoundManagerSuper()
      {
         var _loc2_:MovieClip = null;
         super();
         this._music = NitromeGame.music;
         this._sfx = NitromeGame.sfx;
         var _loc1_:int = 0;
         while(_loc1_ < numChildren)
         {
            _loc2_ = getChildAt(_loc1_) as MovieClip;
            if(_loc2_ != null)
            {
               this.sound_clips[_loc2_.name] = _loc2_;
            }
            _loc1_++;
         }
      }
      
      public function turnOffSfx() : void
      {
         var _temp_1:* = NitromeGame;
         this._sfx = false;
         _temp_1.sfx = false;
      }
      
      public function stopMusic() : void
      {
         var _loc1_:uint = 0;
         while(_loc1_ < this.channels.length)
         {
            if(this.channels[_loc1_] != null)
            {
               this.channels[_loc1_].stop();
            }
            _loc1_++;
         }
      }
      
      public function get sfx() : Boolean
      {
         return this._sfx;
      }
      
      private function fadeOutAction(param1:Event) : void
      {
         if(this.transforms[this.music_type].volume > 0)
         {
            this.transforms[this.music_type].volume -= this.CROSS_FADE_SPEED;
            this.channels[this.music_type].soundTransform = this.transforms[this.music_type];
         }
         if(this.transforms[this.music_type].volume <= 0)
         {
            this.fading = false;
            this.channels[this.music_type].stop();
            this.music_type = NO_MUSIC;
            param1.target.removeEventListener(Event.ENTER_FRAME,this.fadeOutAction);
         }
      }
      
      public function turnOnMusic() : void
      {
         var _temp_1:* = NitromeGame;
         this._music = true;
         _temp_1.music = true;
         if(this.music_type != NO_MUSIC)
         {
            this.playMusic(this.music_type,true);
         }
      }
      
      public function set music(param1:Boolean) : void
      {
         this._music = param1;
      }
      
      public function set sfx(param1:Boolean) : void
      {
         this._sfx = param1;
      }
      
      private function fadeInAction(param1:Event) : void
      {
         if(this.transforms[this.music_type].volume < this.volumes[this.music_type])
         {
            this.transforms[this.music_type].volume += this.CROSS_FADE_SPEED;
            this.channels[this.music_type].soundTransform = this.transforms[this.music_type];
         }
         if(this.transforms[this.music_type].volume >= this.volumes[this.music_type])
         {
            this.fading = false;
            param1.target.removeEventListener(Event.ENTER_FRAME,this.fadeInAction);
         }
      }
      
      public function playMusic(param1:uint, param2:Boolean = false) : void
      {
         var _loc3_:uint = 0;
         if(param2 && this.music_type == NO_MUSIC)
         {
            return;
         }
         if(this.music_type != param1 || param2)
         {
            if(this._music)
            {
               _loc3_ = 0;
               while(_loc3_ < this.music_sounds.length)
               {
                  if(_loc3_ != param1)
                  {
                     if(this.channels[_loc3_] != null)
                     {
                        this.channels[_loc3_].stop();
                     }
                  }
                  _loc3_++;
               }
               this.transforms[param1].volume = this.volumes[param1];
               this.channels[param1] = this.music_sounds[param1].play(0,int.MAX_VALUE,this.transforms[param1]);
            }
            this.music_type = param1;
         }
      }
      
      public function crossFade(param1:int) : void
      {
         if(this.music_type != param1)
         {
            this.fade_from = this.music_type;
            this.music_type = param1;
         }
         if(!this._music || this.fading)
         {
            return;
         }
         this.transforms[param1].volume = 0;
         this.channels[param1] = this.music_sounds[param1].play(0,int.MAX_VALUE,this.transforms[param1]);
         this.fading = true;
         addEventListener(Event.ENTER_FRAME,this.crossFadeAction);
      }
      
      public function playMusicFadeIn(param1:int) : void
      {
         if(this.music_type == param1)
         {
            return;
         }
         this.music_type = param1;
         if(!this._music || this.fading)
         {
            return;
         }
         this.transforms[param1].volume = 0;
         this.fading = true;
         this.channels[param1] = this.music_sounds[param1].play(0,int.MAX_VALUE,this.transforms[param1]);
         addEventListener(Event.ENTER_FRAME,this.fadeInAction);
      }
      
      public function turnOffMusic() : void
      {
         var _loc1_:uint = 0;
         while(_loc1_ < this.channels.length)
         {
            if(this.channels[_loc1_] != null)
            {
               this.channels[_loc1_].stop();
            }
            _loc1_++;
         }
         var _temp_1:* = NitromeGame;
         this._music = false;
         _temp_1.music = false;
      }
      
      public function get music() : Boolean
      {
         return this._music;
      }
      
      public function toggleSfx() : void
      {
         this._sfx = !this._sfx;
         NitromeGame.sfx = !NitromeGame.sfx;
      }
      
      private function crossFadeAction(param1:Event) : void
      {
         if(this.transforms[this.fade_from].volume > 0)
         {
            this.transforms[this.fade_from].volume -= this.CROSS_FADE_SPEED;
            this.channels[this.fade_from].soundTransform = this.transforms[this.fade_from];
         }
         if(this.transforms[this.music_type].volume < this.volumes[this.music_type])
         {
            this.transforms[this.music_type].volume += this.CROSS_FADE_SPEED;
            this.channels[this.music_type].soundTransform = this.transforms[this.music_type];
         }
         if(this.transforms[this.music_type].volume >= this.volumes[this.music_type] && this.transforms[this.fade_from].volume <= 0)
         {
            this.channels[this.fade_from].stop();
            this.fading = false;
            param1.target.removeEventListener(Event.ENTER_FRAME,this.crossFadeAction);
         }
      }
      
      public function stopMusicFadeOut() : void
      {
         if(!this._music || this.fading)
         {
            return;
         }
         this.transforms[this.music_type].volume = this.volumes[this.music_type];
         this.fading = true;
         addEventListener(Event.ENTER_FRAME,this.fadeOutAction);
      }
      
      public function turnOnSfx() : void
      {
         var _temp_1:* = NitromeGame;
         this._sfx = true;
         _temp_1.sfx = true;
      }
      
      public function toggleMusic() : void
      {
         if(this._music)
         {
            this.turnOffMusic();
         }
         else
         {
            this.turnOnMusic();
         }
      }
      
      public function playSound(param1:String) : void
      {
         if(this._sfx)
         {
            if(this.sound_clips[param1] != null)
            {
               this.sound_clips[param1].gotoAndPlay(2);
            }
         }
      }
   }
}

